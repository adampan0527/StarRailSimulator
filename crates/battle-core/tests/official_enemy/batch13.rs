//! Official enemy integration tests (batch13).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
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
            effect_hit_rate_bp: 10_000,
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

fn pela(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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

fn yao_guang(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1502".into(),
        combat_type: CombatType {
            path: CombatPath::Elation,
            element: Element::Physical,
        },
        energy_capacity: 180,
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
            elation_bp: 0,
            break_effect_bp: 0,
            effect_hit_rate_bp: 0,
            effect_resistance_bp: 0,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
        },
        skill_parameters: [
            ("skill.150201".into(), vec![0.9, 0.3]),
            ("skill.150202".into(), vec![3.0, 0.2, 3.0]),
            ("skill.150203".into(), vec![5.0, 0.2, 3.0, 20.0, 1.0]),
            ("skill.150204".into(), vec![0.2]),
            ("skill.150220".into(), vec![1.0, 1.0, 0.16, 3.0, 5.0, 0.2]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn unit<'a>(snapshot: &'a Snapshot, unit_id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|u| u.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn act(battle: &mut Battle<'_>, actor_id: &str, action: Action, target: Option<&str>) {
    let snap = battle.snapshot();
    battle
        .apply(&Command {
            decision_index: snap.decision_index,
            actor_id: actor_id.into(),
            action,
            target_id: target.map(Into::into),
        })
        .expect("command should succeed");
}

fn step_basic(battle: &mut Battle<'_>, target: &str) {
    let snap = battle.snapshot();
    let actor = snap
        .ordinary_actor_id
        .expect("expected active ordinary actor");
    act(battle, &actor, Action::Basic, Some(target));
}

#[test]
fn batch13_official_enemy_stats_and_support() {
    for id in ["5012010", "5012020", "5012030", "5012040", "5012050"] {
        assert!(
            supports_official_enemy(id),
            "enemy {id} should be supported"
        );
    }

    // 5012010 全自动魔仙棒 (Lv 80, HardLevelGroup 1): HP base 232.5, ATK 18, DEF 210, SPD 144, Stance 90 -> 30 toughness
    let wand = official_enemy_stats("5012010", 80).expect("5012010 stats");
    assert_eq!(wand.max_toughness, 30);
    assert!(wand.weaknesses[Element::Physical.index()]);
    assert!(wand.weaknesses[Element::Imaginary.index()]);
    assert_eq!(wand.resist_bp[Element::Physical.index()], 0);
    assert_eq!(wand.resist_bp[Element::Imaginary.index()], 0);
    assert_eq!(wand.resist_bp[Element::Quantum.index()], 2_000);
    assert_eq!(wand.initial_delay_ratio_bp, 10_000);

    // 5012020 治安忠犬 (Lv 80): HP base 209.25 (< 5012010), Weaknesses Ice/Imaginary
    let hound = official_enemy_stats("5012020", 80).expect("5012020 stats");
    assert!(hound.hp < wand.hp);
    assert_eq!(hound.max_toughness, 30);
    assert!(hound.weaknesses[Element::Ice.index()]);
    assert!(hound.weaknesses[Element::Imaginary.index()]);
    assert_eq!(hound.resist_bp[Element::Ice.index()], 0);
    assert_eq!(hound.resist_bp[Element::Imaginary.index()], 0);
    assert_eq!(hound.resist_bp[Element::Physical.index()], 2_000);

    // 5012030 攻击性阅读物 (Lv 80): SPD base 100 (< 144), Weaknesses Physical/Fire/Thunder, StatusRES 0.1
    let book = official_enemy_stats("5012030", 80).expect("5012030 stats");
    assert_eq!(book.hp, wand.hp);
    assert!(book.speed_micros < wand.speed_micros);
    assert_eq!(book.max_toughness, 30);
    assert!(book.weaknesses[Element::Physical.index()]);
    assert!(book.weaknesses[Element::Fire.index()]);
    assert!(book.weaknesses[Element::Thunder.index()]);
    assert_eq!(book.resist_bp[Element::Physical.index()], 0);
    assert_eq!(book.resist_bp[Element::Fire.index()], 0);
    assert_eq!(book.resist_bp[Element::Thunder.index()], 0);
    assert_eq!(book.resist_bp[Element::Ice.index()], 2_000);
    assert!(book.effect_resistance_bp < wand.effect_resistance_bp);

    // 5012040 助手涂鸦•拖稿: Ice RES +80% (8_000), Thunder/Wind RES -20% (-2_000), others +20% (2_000)
    let slacker = official_enemy_stats("5012040", 80).expect("5012040 stats");
    assert_eq!(slacker.hp, wand.hp);
    assert_eq!(slacker.max_toughness, 30);
    assert!(slacker.weaknesses[Element::Thunder.index()]);
    assert!(slacker.weaknesses[Element::Wind.index()]);
    assert_eq!(slacker.resist_bp[Element::Ice.index()], 8_000);
    assert_eq!(slacker.resist_bp[Element::Thunder.index()], -2_000);
    assert_eq!(slacker.resist_bp[Element::Wind.index()], -2_000);
    assert_eq!(slacker.resist_bp[Element::Physical.index()], 2_000);

    // 5012050 助手涂鸦•赶稿: Wind RES +80% (8_000), Ice/Thunder RES -20% (-2_000), others +20% (2_000)
    let rusher = official_enemy_stats("5012050", 80).expect("5012050 stats");
    assert_eq!(rusher.hp, wand.hp);
    assert_eq!(rusher.max_toughness, 30);
    assert!(rusher.weaknesses[Element::Ice.index()]);
    assert!(rusher.weaknesses[Element::Thunder.index()]);
    assert_eq!(rusher.resist_bp[Element::Wind.index()], 8_000);
    assert_eq!(rusher.resist_bp[Element::Ice.index()], -2_000);
    assert_eq!(rusher.resist_bp[Element::Thunder.index()], -2_000);
    assert_eq!(rusher.resist_bp[Element::Physical.index()], 2_000);
}

#[test]
fn wand_5012010_smile_magic_triggers_once_grants_punchline_and_hits_all_three_prizes() {
    let mut saw_attack_up = false;
    let mut saw_advance = false;
    let mut saw_shake = false;

    for seed in 1_u32..=40 {
        let plan = PreparedBattle::official_encounter(
            &[arlan("hero", 300_000_000, 30_000, 500)],
            &[vec![
                enemy("wand", "5012010", 80),
                enemy("mate", "5012030", 80),
            ]],
            seed,
            3,
        )
        .expect("plan");
        let mut battle = Battle::start(&plan, LogMode::Detailed);
        step_basic(&mut battle, "wand");

        let events = battle.events();
        let punchlines: Vec<_> = events
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Punchline { before, after } => Some((before, after)),
                _ => None,
            })
            .collect();
        assert_eq!(
            punchlines,
            vec![(0, 3)],
            "first hit on 5012010 must grant +3 punchline (seed {seed})"
        );

        let attack_up = events.iter().any(|e| {
            e.source_id.as_deref() == Some("wand")
                && e.target_id.as_deref() == Some("wand")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        });
        let advanced_both = events.iter().any(|e| {
            e.source_id.as_deref() == Some("wand")
                && e.target_id.as_deref() == Some("mate")
                && matches!(
                    e.kind,
                    EventKind::GaugeShifted {
                        before_quanta,
                        after_quanta
                    } if after_quanta < before_quanta
                )
        });
        let shook_mate = events.iter().any(|e| {
            e.source_id.as_deref() == Some("wand")
                && e.target_id.as_deref() == Some("mate")
                && e.kind == EventKind::StatusApplied(StatusKind::StrongReverberation)
        });
        assert!(
            attack_up || advanced_both || shook_mate,
            "one of the 3 Happy Spell outcomes should trigger (seed {seed})"
        );
        saw_attack_up |= attack_up;
        saw_advance |= advanced_both;
        saw_shake |= shook_mate;

        // Second attack must NOT retrigger Smile Magic (+3 punchline is one-time only).
        if battle.outcome() == Outcome::Ongoing
            && battle.snapshot().ordinary_actor_id.as_deref() == Some("hero")
        {
            let before_count = battle
                .events()
                .iter()
                .filter(|e| matches!(e.kind, EventKind::Punchline { .. }))
                .count();
            step_basic(&mut battle, "wand");
            let after_count = battle
                .events()
                .iter()
                .filter(|e| matches!(e.kind, EventKind::Punchline { .. }))
                .count();
            assert_eq!(
                before_count, after_count,
                "Smile Magic must not retrigger on second attack"
            );
        }
    }

    assert!(
        saw_attack_up,
        "should observe Prize 1 (+50% ATK) across seeds"
    );
    assert!(
        saw_advance,
        "should observe Prize 2 (50% all-enemy advance) across seeds"
    );
    assert!(
        saw_shake,
        "should observe Prize 3 (StrongReverberation on teammates) across seeds"
    );
}

#[test]
fn wand_5012010_skill01_single_quantum_hit_and_energy() {
    let plan = PreparedBattle::official_encounter(
        &[arlan("hero", 130_000_000, 30_000, 500)],
        &[vec![enemy("wand", "5012010", 80)]],
        7,
        3,
    )
    .expect("plan");
    let battle = Battle::start(&plan, LogMode::Detailed);
    let events = battle.events();
    let wand_hits: Vec<_> = events
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("wand")
                && e.target_id.as_deref() == Some("hero")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .collect();
    assert_eq!(
        wand_hits.len(),
        1,
        "Skill01 should deal 1 direct Quantum hit"
    );
    assert!(
        events.iter().any(|e| {
            e.source_id.as_deref() == Some("wand")
                && e.target_id.as_deref() == Some("hero")
                && matches!(
                    e.kind,
                    EventKind::Energy {
                        before_milli,
                        after_milli
                    } if after_milli - before_milli == 10_000
                )
        }),
        "Skill01 should grant 10 Energy (10_000 milli) to hit target"
    );
}

#[test]
fn hound_5012020_guards_highest_rank_redirects_damage_and_grants_punchline() {
    // Hound (SPD 144) acts before hero (SPD 100) and guards elite 1003010 (rank 2) over normal 5012040 (rank 1).
    let plan = PreparedBattle::official_encounter(
        &[arlan("hero", 100_000_000, 30_000, 2_000)],
        &[vec![
            enemy("hound", "5012020", 80),
            enemy("normal", "5012040", 80),
            enemy("elite", "1003010", 80),
        ]],
        11,
        3,
    )
    .expect("plan");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let before_attack = battle.snapshot();
    let elite_hp_before = unit(&before_attack, "elite").hp;
    let hound_hp_before = unit(&before_attack, "hound").hp;

    // Verify Hound applied Loyal Guard to the highest-rank teammate (elite).
    assert!(
        battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("hound")
                && e.target_id.as_deref() == Some("elite")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Hound should guard the highest-rank teammate (elite)"
    );

    // Attack the guarded elite: 100% of damage redirects to Hound, elite loses 0 HP, team gains +3 Punchline.
    step_basic(&mut battle, "elite");
    let after_attack = battle.snapshot();
    assert_eq!(
        unit(&after_attack, "elite").hp,
        elite_hp_before,
        "guarded elite should take 0 HP loss when redirected to Hound"
    );
    assert!(
        unit(&after_attack, "hound").hp < hound_hp_before,
        "Hound should absorb the redirected damage"
    );
    assert!(
        battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("hound")
                && e.kind
                    == EventKind::Punchline {
                        before: 0,
                        after: 3,
                    }
        }),
        "triggering Loyal Guard should grant +3 Punchline"
    );
}

#[test]
fn hound_5012020_solo_uses_skill01_arrest() {
    let plan = PreparedBattle::official_encounter(
        &[arlan("hero", 130_000_000, 30_000, 500)],
        &[vec![enemy("hound", "5012020", 80)]],
        13,
        3,
    )
    .expect("plan");
    let battle = Battle::start(&plan, LogMode::Detailed);
    let events = battle.events();
    let hits: Vec<_> = events
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("hound")
                && e.target_id.as_deref() == Some("hero")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "solo Hound should use Skill01 (1 direct hit)"
    );
    assert!(
        events.iter().any(|e| {
            e.source_id.as_deref() == Some("hound")
                && e.target_id.as_deref() == Some("hero")
                && matches!(
                    e.kind,
                    EventKind::Energy {
                        before_milli,
                        after_milli
                    } if after_milli - before_milli == 10_000
                )
        }),
        "Skill01 should grant 10 Energy to hit target"
    );
}

#[test]
fn book_5012030_curse_of_knowledge_dispelled_by_elation_damage() {
    // Yao Guang (Elation) triggers Aha instant (ElationDamage) which dispels 饱读感 on 5012030.
    // Use Pela (Ice, NOT a weakness of 5012030) so her Basic never breaks toughness and her Direct hit
    // amount before vs after dispel compares apples-to-apples (50% DR vs 0% DR = 2.0x!).
    let plan = PreparedBattle::official_encounter(
        &[
            yao_guang("yao", 180_000_000, 30_000, 1_000),
            pela("pela", 170_000_000, 30_000, 1_500),
        ],
        &[vec![enemy("book", "5012030", 80)]],
        17,
        3,
    )
    .expect("plan");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let last_pela_direct = |battle: &Battle<'_>| {
        battle
            .events()
            .iter()
            .rev()
            .find_map(|e| match e.kind {
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } if e.source_id.as_deref() == Some("pela")
                    && e.target_id.as_deref() == Some("book") =>
                {
                    Some(amount)
                }
                _ => None,
            })
            .expect("pela direct damage event")
    };

    // Step 1: Yao Guang Skill (grants Punchline, does not deal ElationDamage yet).
    act(&mut battle, "yao", Action::Skill, None);
    // Step 2: Pela Basic while 饱读感 (50% DR) is still active.
    step_basic(&mut battle, "book");
    let dr_damage = last_pela_direct(&battle);
    assert!(dr_damage > 0);

    // Advance until Aha acts and deals ElationDamage, which expires EnemyEnhanced on book.
    let mut dispelled = false;
    for _ in 0..16 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|e| {
            e.target_id.as_deref() == Some("book")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }) {
            dispelled = true;
            if snap.ordinary_actor_id.as_deref() == Some("pela") {
                break;
            }
        }
        let Some(actor) = snap.ordinary_actor_id else {
            break;
        };
        let (action, target) = if actor == "yao" && snap.skill_points > 0 {
            (Action::Skill, None)
        } else {
            (Action::Basic, Some("book"))
        };
        act(&mut battle, &actor, action, target);
    }
    assert!(dispelled, "ElationDamage must dispel 饱读感 on 5012030");
    assert!(
        battle.events().iter().any(|e| {
            e.target_id.as_deref() == Some("book")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Elation,
                        ..
                    }
                )
        }),
        "book should have been hit by ElationDamage"
    );

    // After dispel, Pela's Basic loses the 50% DR (2.0x) plus Yao Guang's 16% Vulnerability (2.32x).
    assert_eq!(battle.outcome(), Outcome::Ongoing);
    assert_eq!(battle.snapshot().ordinary_actor_id.as_deref(), Some("pela"));
    step_basic(&mut battle, "book");
    let normal_damage = last_pela_direct(&battle);
    assert!(
        normal_damage >= dr_damage * 2,
        "damage after 饱读感 dispel ({normal_damage}) should be at least 2x 50%-DR damage ({dr_damage})"
    );
}

#[test]
fn book_5012030_curse_of_knowledge_dispelled_at_20_punchline() {
    // No Elation ally (so Aha never deals ElationDamage): 3 Wands (+9 Punchline) + repeated Hound
    // Loyal Guard triggers (+3 each) reach >= 20 Punchline without ever dealing ElationDamage to book!
    let plan = PreparedBattle::official_encounter(
        &[pela("pela", 220_000_000, 60_000, 100)],
        &[vec![
            enemy("wand1", "5012010", 80),
            enemy("wand2", "5012010", 80),
            enemy("wand3", "5012010", 80),
            enemy("hound", "5012020", 80),
            enemy("book", "5012030", 80),
        ]],
        23,
        3,
    )
    .expect("plan");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let wand_targets = ["wand1", "wand2", "wand3"];
    let mut wand_idx = 0;
    for _ in 0..25 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        if battle.events().iter().any(|e| {
            e.target_id.as_deref() == Some("book")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }) {
            break;
        }
        let Some(ref actor) = snap.ordinary_actor_id else {
            break;
        };
        // First trigger all 3 Wands (+9 Punchline), then hit whichever teammate Hound last guarded (+3 each).
        let target = if wand_idx < wand_targets.len() && unit(&snap, wand_targets[wand_idx]).hp > 0
        {
            let t = wand_targets[wand_idx];
            wand_idx += 1;
            t
        } else {
            battle
                .events()
                .iter()
                .rev()
                .find_map(|e| {
                    if e.source_id.as_deref() == Some("hound")
                        && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    {
                        e.target_id.as_deref()
                    } else {
                        None
                    }
                })
                .unwrap_or("wand1")
        };
        let target_owned = target.to_string();
        act(&mut battle, actor, Action::Basic, Some(&target_owned));
    }

    let events = battle.events();
    let reached_20 = events.iter().any(|e| {
        matches!(
            e.kind,
            EventKind::Punchline { after, .. } if after >= 20
        )
    });
    assert!(reached_20, "team should reach >= 20 Punchline");
    assert!(
        !events.iter().any(|e| matches!(
            e.kind,
            EventKind::Damage {
                kind: DamageKind::Elation,
                ..
            }
        )),
        "no ElationDamage should occur in this test"
    );
    assert!(
        events.iter().any(|e| {
            e.target_id.as_deref() == Some("book")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "reaching >= 20 Punchline must dispel 饱读感 on 5012030"
    );
}

#[test]
fn slacker_5012040_vulnerability_debuff_and_signed_resistances() {
    // 1. Slacker acts first (SPD 144 > hero SPD 80) -> deals Ice hit + applies 30% Vulnerability (2t).
    let plan = PreparedBattle::official_encounter(
        &[arlan("hero", 80_000_000, 30_000, 1_500)],
        &[vec![enemy("slacker", "5012040", 80)]],
        29,
        3,
    )
    .expect("plan");
    let battle = Battle::start(&plan, LogMode::Detailed);
    let events = battle.events();
    assert!(
        events.iter().any(|e| {
            e.source_id.as_deref() == Some("slacker")
                && e.target_id.as_deref() == Some("hero")
                && e.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
        }),
        "5012040 Skill01 must apply Vulnerability (+30% DMG taken, 2t)"
    );

    // 2. Verify signed resistances: Arlan (Thunder, -20% RES -> 1.2x) deals ~6x more than Pela (Ice, +80% RES -> 0.2x)
    // when both have identical ATK and 100% Basic multiplier!
    let thunder_plan = PreparedBattle::official_encounter(
        &[arlan("hero", 250_000_000, 30_000, 2_000)],
        &[vec![enemy("slacker", "5012040", 80)]],
        31,
        3,
    )
    .expect("thunder plan");
    let mut thunder_battle = Battle::start(&thunder_plan, LogMode::Off);
    let hp_before_t = unit(&thunder_battle.snapshot(), "slacker").hp;
    step_basic(&mut thunder_battle, "slacker");
    let thunder_dmg = hp_before_t - unit(&thunder_battle.snapshot(), "slacker").hp;

    let ice_plan = PreparedBattle::official_encounter(
        &[pela("hero", 250_000_000, 30_000, 2_000)],
        &[vec![enemy("slacker", "5012040", 80)]],
        31,
        3,
    )
    .expect("ice plan");
    let mut ice_battle = Battle::start(&ice_plan, LogMode::Off);
    let hp_before_i = unit(&ice_battle.snapshot(), "slacker").hp;
    step_basic(&mut ice_battle, "slacker");
    let ice_dmg = hp_before_i - unit(&ice_battle.snapshot(), "slacker").hp;

    // 1.2 / 0.2 = 6.0x ratio (allowing tiny integer truncation tolerance).
    assert!(
        thunder_dmg >= ice_dmg * 5 && thunder_dmg <= ice_dmg * 7,
        "Thunder (-20% RES, {thunder_dmg}) should deal ~6x Ice (+80% RES, {ice_dmg}) to 5012040"
    );
}

#[test]
fn rusher_5012050_wind_shear_and_negative_ice_resistance() {
    let plan = PreparedBattle::official_encounter(
        &[pela("hero", 80_000_000, 30_000, 2_000)],
        &[vec![enemy("rusher", "5012050", 80)]],
        37,
        3,
    )
    .expect("plan");
    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let events = battle.events();
    // Verify Wind Shear ticks on hero's turn after rusher's Skill01 hit.
    assert!(
        events.iter().any(|e| {
            e.target_id.as_deref() == Some("hero")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::DamageOverTime,
                        hp_loss,
                        ..
                    } if hp_loss > 0
                )
        }),
        "Wind Shear from 5012050 must deal DoT damage at hero turn start"
    );

    // Verify Pela's Ice hit benefits from -20% Ice RES (1.2x vs 0.8x against 5012010's +20% Ice RES).
    let hp_before_rusher = unit(&battle.snapshot(), "rusher").hp;
    step_basic(&mut battle, "rusher");
    let ice_vs_rusher = hp_before_rusher - unit(&battle.snapshot(), "rusher").hp;

    let normal_ice_plan = PreparedBattle::official_encounter(
        &[pela("hero", 250_000_000, 30_000, 2_000)],
        &[vec![enemy("wand", "5012010", 80)]],
        37,
        3,
    )
    .expect("wand plan");
    let mut normal_battle = Battle::start(&normal_ice_plan, LogMode::Off);
    let hp_before_wand = unit(&normal_battle.snapshot(), "wand").hp;
    step_basic(&mut normal_battle, "wand");
    let ice_vs_wand = hp_before_wand - unit(&normal_battle.snapshot(), "wand").hp;

    // 1.2 / 0.8 = 1.5x ratio.
    assert!(
        ice_vs_rusher > ice_vs_wand * 14 / 10 && ice_vs_rusher < ice_vs_wand * 16 / 10,
        "Ice vs 5012050 (-20% RES, {ice_vs_rusher}) should be ~1.5x Ice vs 5012010 (+20% RES, {ice_vs_wand})"
    );
}

#[test]
fn batch13_log_mode_off_matches_detailed_determinism() {
    let run = |mode: LogMode| {
        let plan = PreparedBattle::official_encounter(
            &[
                yao_guang("yao", 180_000_000, 30_000, 1_500),
                arlan("arlan", 160_000_000, 30_000, 1_800),
                pela("pela", 150_000_000, 30_000, 1_400),
            ],
            &[vec![
                enemy("wand", "5012010", 80),
                enemy("hound", "5012020", 80),
                enemy("book", "5012030", 80),
                enemy("slacker", "5012040", 80),
                enemy("rusher", "5012050", 80),
            ]],
            2026,
            3,
        )
        .expect("plan");
        let mut battle = Battle::start(&plan, mode);
        let targets = ["wand", "book", "hound", "slacker", "rusher"];
        for step in 0..20 {
            let snap = battle.snapshot();
            if snap.outcome != Outcome::Ongoing {
                break;
            }
            let Some(ref actor) = snap.ordinary_actor_id else {
                break;
            };
            let living_target = targets
                .iter()
                .cycle()
                .skip(step % targets.len())
                .take(targets.len())
                .find(|&&id| unit(&snap, id).hp > 0)
                .copied();
            let Some(target) = living_target else {
                break;
            };
            let (action, cmd_target) = if actor == "yao" && snap.skill_points > 0 && step % 2 == 0 {
                (Action::Skill, None)
            } else {
                (Action::Basic, Some(target))
            };
            act(&mut battle, actor, action, cmd_target);
        }
        battle.snapshot()
    };

    let off = run(LogMode::Off);
    let detailed = run(LogMode::Detailed);
    assert_eq!(
        off, detailed,
        "LogMode::Off and LogMode::Detailed must be bit-for-bit identical"
    );
}
