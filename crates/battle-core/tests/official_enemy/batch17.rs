//! Official enemy integration tests (batch17).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

fn base_stats(speed_micros: u64, hp: u32, attack: u32) -> OfficialStats {
    OfficialStats {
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
    }
}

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
        stats: base_stats(speed_micros, hp, attack),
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
        stats: base_stats(speed_micros, hp, attack),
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

fn seele(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "character.1102".into(),
        combat_type: CombatType {
            path: CombatPath::Hunt,
            element: Element::Quantum,
        },
        energy_capacity: 120,
        level: 80,
        stats: base_stats(speed_micros, hp, attack),
        skill_parameters: [
            ("skill.110201".into(), vec![1.0]),
            ("skill.110202".into(), vec![2.2, 0.25, 2.0]),
            ("skill.110203".into(), vec![4.25]),
            ("skill.110204".into(), vec![0.8, 1.0]),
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
            effect_hit_rate_bp: 10_000,
            ..base_stats(speed_micros, hp, attack)
        },
        skill_parameters: [
            ("skill.100401".into(), vec![1.0]),
            ("skill.100402".into(), vec![0.72, 0.75, 0.12, 2.0]),
            ("skill.100403".into(), vec![1.5, 1.0, 0.4, 0.1]),
            ("skill.100404".into(), vec![0.6]),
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
        stats: base_stats(speed_micros, hp, attack),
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

fn unit_by_id<'a>(snapshot: &'a Snapshot, unit_id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|unit| unit.unit_id == unit_id)
        .unwrap_or_else(|| panic!("missing unit {unit_id}"))
}

fn choose_action(
    battle: &Battle<'_>,
    actor_id: &str,
    action: Action,
    target_id: Option<&str>,
) -> Command {
    battle
        .legal_actions()
        .into_iter()
        .find(|cmd| {
            cmd.actor_id == actor_id
                && cmd.action == action
                && match target_id {
                    Some(tid) => cmd.target_id.as_deref() == Some(tid),
                    None => true,
                }
        })
        .unwrap_or_else(|| panic!("no legal action {action:?} for {actor_id} -> {target_id:?}"))
}

#[test]
fn batch17_all_six_elites_are_supported_with_exact_4_7_0_stats() {
    let ids = [
        "5013010", "5013030", "5013040", "5013050", "5013060", "5013070",
    ];
    for id in ids {
        assert!(
            supports_official_enemy(id),
            "Batch 17 elite {id} must be registered"
        );
    }

    // 5013010 摇滚狂徒: hpBase 1674, spd 132 (158.4 at Lv80), stance 360 (120 toughness),
    // initDelay 0.25 (2500 bp), effRes 0.2 (+0.1 Lv80 curve = 3000 bp), Weak: Phys/Fire/Wind
    let rock = official_enemy_stats("5013010", 80).expect("5013010 stats");
    assert_eq!(rock.max_toughness, 120);
    assert_eq!(rock.speed_micros, 158_400_000);
    assert_eq!(rock.initial_delay_ratio_bp, 2_500);
    assert_eq!(rock.effect_resistance_bp, 3_000);
    assert!(rock.weaknesses[Element::Physical.index()]);
    assert!(rock.weaknesses[Element::Fire.index()]);
    assert!(rock.weaknesses[Element::Wind.index()]);
    assert!(!rock.weaknesses[Element::Imaginary.index()]);
    assert_eq!(rock.resist_bp[Element::Physical.index()], 0);
    assert_eq!(rock.resist_bp[Element::Imaginary.index()], 2_000);

    // 5013030 画板孔雀: hpBase 1488, spd 144 (172.8 at Lv80), stance 360 (120 toughness),
    // initDelay 1.0, effRes 0.2 (3000 bp), no base weaknesses, 0% all base RES
    let peacock = official_enemy_stats("5013030", 80).expect("5013030 stats");
    assert_eq!(peacock.max_toughness, 120);
    assert_eq!(peacock.speed_micros, 172_800_000);
    assert_eq!(peacock.initial_delay_ratio_bp, 10_000);
    assert_eq!(peacock.effect_resistance_bp, 3_000);
    assert!(peacock.weaknesses.iter().all(|&w| !w));
    assert!(peacock.resist_bp.iter().all(|&r| r == 0));

    // 5013040-5013070 破晓战队 (苍翼/赤焰/曙光/灰烬):
    // hpBase 1395, spd 120 (144 at Lv80), stance 480 (160 toughness), initDelay 1.0, effRes 0.2 (3000 bp),
    // 80% own-element RES, 0% on 3 weaknesses, 20% on other 3 elements.
    let ranger_specs = [
        (
            "5013040",
            Element::Quantum,
            [Element::Physical, Element::Fire, Element::Imaginary],
        ),
        (
            "5013050",
            Element::Fire,
            [Element::Physical, Element::Quantum, Element::Imaginary],
        ),
        (
            "5013060",
            Element::Imaginary,
            [Element::Physical, Element::Fire, Element::Quantum],
        ),
        (
            "5013070",
            Element::Physical,
            [Element::Fire, Element::Quantum, Element::Imaginary],
        ),
    ];
    for (id, own, weaks) in ranger_specs {
        let stats = official_enemy_stats(id, 80).expect(id);
        assert_eq!(stats.max_toughness, 160, "{id} toughness");
        assert_eq!(stats.speed_micros, 144_000_000, "{id} speed");
        assert_eq!(stats.initial_delay_ratio_bp, 10_000, "{id} initDelay");
        assert_eq!(stats.effect_resistance_bp, 3_000, "{id} effRes");
        assert_eq!(stats.resist_bp[own.index()], 8_000, "{id} own 80% RES");
        assert!(!stats.weaknesses[own.index()], "{id} not weak to own");
        for w in weaks {
            assert!(stats.weaknesses[w.index()], "{id} weak to {w:?}");
            assert_eq!(stats.resist_bp[w.index()], 0, "{id} 0% RES to {w:?}");
        }
    }
}

#[test]
fn rock_rebel_5013010_ai_cycle_sweeps_charge_finale_and_hype_up() {
    let prepared = PreparedBattle::official_encounter(
        &[
            arlan("ally.1", 60_000_000, 100_000, 10),
            hook("ally.2", 59_000_000, 100_000, 10),
            seele("ally.3", 58_000_000, 100_000, 10),
            welt("ally.4", 57_000_000, 100_000, 10),
        ],
        &[vec![
            enemy("enemy.rock", "5013010", 80),
            enemy("enemy.mate", "5013040", 80),
        ]],
        1,
        3,
    )
    .expect("prepared battle");

    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    let mut rock_turns = 0;
    let mut saw_charge = false;
    let mut saw_finale_cleared_charge = false;
    let mut saw_mate_speed_up = false;
    let mut turn1_hit_ally4 = false;
    let mut turn3_hit_ally1 = false;

    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let cmd = battle.legal_actions()[0].clone();
        let before = battle.events().len();
        battle.apply(&cmd).expect("apply");
        let slice = &battle.events()[before..];

        let mut in_rock_turn = false;
        for ev in slice {
            if ev.kind == EventKind::TurnStarted && ev.source_id.as_deref() == Some("enemy.rock") {
                rock_turns += 1;
                in_rock_turn = true;
            } else if ev.kind == EventKind::TurnStarted {
                in_rock_turn = false;
            }
            if !in_rock_turn {
                continue;
            }
            match ev.kind {
                EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    if ev.source_id.as_deref() == Some("enemy.rock") =>
                {
                    saw_charge = true;
                }
                EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    if ev.source_id.as_deref() == Some("enemy.rock") =>
                {
                    saw_finale_cleared_charge = true;
                }
                EventKind::StatusApplied(StatusKind::SpeedUp)
                    if ev.source_id.as_deref() == Some("enemy.rock")
                        && ev.target_id.as_deref() == Some("enemy.mate") =>
                {
                    saw_mate_speed_up = true;
                }
                EventKind::Damage { .. } if ev.source_id.as_deref() == Some("enemy.rock") => {
                    if rock_turns == 1 && ev.target_id.as_deref() == Some("ally.4") {
                        turn1_hit_ally4 = true;
                    }
                    if rock_turns == 3 && ev.target_id.as_deref() == Some("ally.1") {
                        turn3_hit_ally1 = true;
                    }
                }
                _ => {}
            }
        }
        if rock_turns >= 3 && saw_mate_speed_up {
            break;
        }
    }

    assert!(
        rock_turns >= 3,
        "Rock Rebel should complete at least 3 turns (got {rock_turns})"
    );
    assert!(
        !turn1_hit_ally4,
        "Turn 1 Left Sweep must only hit leftmost 3 allies (1,2,3), not ally.4"
    );
    assert!(saw_charge, "Turn 1 Action 2 must use Skill03 演出彩排");
    assert!(
        saw_finale_cleared_charge,
        "Turn 2 must unleash Skill04 摇滚时刻！ and clear charge"
    );
    assert!(
        !turn3_hit_ally1,
        "Turn 3 Right Sweep must only hit rightmost 3 allies (2,3,4), not ally.1"
    );
    assert!(
        saw_mate_speed_up,
        "Turn 3 Action 2 non-Elation Skill05 燥起来吧！ must grant +50% SPD to teammate"
    );
}

#[test]
fn rock_rebel_5013010_aha_instant_cancels_charge_and_triggers_elation_hype_up() {
    let prepared = PreparedBattle::official_encounter(
        &[
            yao_guang("ally.yg", 110_000_000, 100_000, 10),
            arlan("ally.arlan", 100_000_000, 100_000, 10),
        ],
        &[vec![
            enemy("enemy.rock", "5013010", 80),
            enemy("enemy.mate", "5013040", 80),
        ]],
        7,
        3,
    )
    .expect("prepared battle");

    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    let mut saw_aha_cancelled_charge = false;
    let mut saw_charge_vuln = false;
    let mut saw_friendly_fire = false;
    let mut saw_rock_punchline_gain = false;

    for _ in 0..30 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let actor_id = legal[0].actor_id.clone();
        let cmd = if actor_id == "ally.yg" {
            legal
                .iter()
                .find(|c| c.action == Action::Skill)
                .cloned()
                .unwrap_or_else(|| legal[0].clone())
        } else {
            legal[0].clone()
        };
        let before = battle.events().len();
        battle.apply(&cmd).expect("apply");
        let slice = &battle.events()[before..];

        let mut in_aha = false;
        for ev in slice {
            if matches!(ev.kind, EventKind::AhaInstant { .. }) {
                in_aha = true;
            }
            if in_aha
                && ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                && ev.source_id.as_deref() == Some("enemy.rock")
            {
                saw_aha_cancelled_charge = true;
            }
            if in_aha
                && ev.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
                && ev.target_id.as_deref() == Some("enemy.rock")
            {
                saw_charge_vuln = true;
            }
            if matches!(ev.kind, EventKind::Punchline { before, after } if after >= before + 10)
                && ev.source_id.as_deref() == Some("enemy.rock")
            {
                saw_rock_punchline_gain = true;
            }
            if matches!(ev.kind, EventKind::Damage { hp_loss, .. } if hp_loss > 0)
                && ev.source_id.as_deref() == Some("enemy.rock")
                && ev.target_id.as_deref() == Some("enemy.mate")
            {
                saw_friendly_fire = true;
            }
        }
        if saw_aha_cancelled_charge && saw_charge_vuln && saw_friendly_fire {
            break;
        }
    }

    assert!(
        saw_aha_cancelled_charge,
        "Aha Instant must immediately cancel Rock Rebel's Skill03 charge"
    );
    assert!(
        saw_charge_vuln,
        "Cancelled Skill03 charge must apply +40% Vulnerability to Rock Rebel"
    );
    assert!(
        saw_rock_punchline_gain,
        "Rock Rebel must grant +10 Punchline on Aha Instant charge interrupt / Elation Skill05"
    );
    assert!(
        saw_friendly_fire,
        "Elation Skill05 燥起来吧！ must deal 10% Max HP friendly fire to teammate"
    );
}

#[test]
fn palette_peacock_5013030_pigments_colorful_punchline_additional_damage_and_color_break() {
    // Yao Guang (Physical, Elation) + Hook (Fire) vs Palette Peacock
    // 6 Fire attacks from Hook -> fills all 6 pigments with Fire -> enters Colorful!
    // Grants 5 * 6 = 30 Punchline, implants Fire weakness + -60% Fire RES, enables 2 actions/turn.
    let prepared = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 450_000_000, 100_000, 10),
            arlan("ally.arlan", 60_000_000, 100_000, 10),
        ],
        &[vec![enemy("enemy.peacock", "5013030", 80)]],
        3,
        3,
    )
    .expect("prepared battle");

    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    let mut hook_attacks = 0;
    let mut saw_colorful_enter = false;
    let mut saw_30_punchline = false;
    let mut saw_additional_color_damage = false;
    let mut saw_colorful_exit = false;

    for _ in 0..40 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let actor_id = legal[0].actor_id.clone();
        let cmd = if actor_id == "ally.hook" && hook_attacks < 6 {
            hook_attacks += 1;
            choose_action(&battle, "ally.hook", Action::Basic, Some("enemy.peacock"))
        } else {
            choose_action(&battle, &actor_id, Action::Basic, Some("enemy.peacock"))
        };
        let before = battle.events().len();
        battle.apply(&cmd).expect("apply");
        let slice = &battle.events()[before..];

        for ev in slice {
            if ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && ev.source_id.as_deref() == Some("enemy.peacock")
            {
                saw_colorful_enter = true;
            }
            if matches!(ev.kind, EventKind::Punchline { before, after } if after - before == 30)
                && ev.source_id.as_deref() == Some("enemy.peacock")
            {
                saw_30_punchline = true;
            }
            if matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount,
                    ..
                } if amount > 0
            ) && ev.source_id.as_deref() == Some("enemy.peacock")
                && ev.target_id.as_deref() != Some("enemy.peacock")
            {
                saw_additional_color_damage = true;
            }
            if ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                && ev.source_id.as_deref() == Some("enemy.peacock")
            {
                saw_colorful_exit = true;
            }
        }

        // Before 6 attacks, Peacock must still be unbroken (toughness >= 1) and Colorless
        if hook_attacks < 6 {
            let snap = battle.snapshot();
            assert!(
                unit_by_id(&snap, "enemy.peacock").toughness >= 1,
                "Colorless Peacock toughness must not drop below 1"
            );
        }
        if saw_colorful_enter && saw_additional_color_damage && saw_colorful_exit {
            break;
        }
    }

    assert!(
        saw_colorful_enter,
        "Peacock must enter Colorful state after 6 pigment attacks"
    );
    assert!(
        saw_30_punchline,
        "6 identical Fire pigments must grant 5 * 6 = 30 Punchline on Colorful transition"
    );
    assert!(
        saw_additional_color_damage,
        "Colorful Peacock skills must deal Additional pigment follow-up damage"
    );
    assert!(
        saw_colorful_exit,
        "Colorful Peacock must revert to Colorless at turn end once all pigments are consumed (or after break recovery)"
    );
}

#[test]
fn palette_peacock_5013030_color_break_deals_max_hp_self_damage_per_remaining_pigment() {
    // 6 Fire attacks enter Colorful (implanting Fire weakness), then Hook breaks Peacock immediately
    // with 6 pigments remaining -> Peacock takes 6 * 3% = 18% Max HP additional self-damage!
    let prepared = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 600_000_000, 100_000, 10),
            yao_guang("ally.yg", 590_000_000, 100_000, 10),
            seele("ally.seele", 580_000_000, 100_000, 10),
            welt("ally.welt", 570_000_000, 100_000, 10),
        ],
        &[vec![enemy("enemy.peacock", "5013030", 80)]],
        11,
        5,
    )
    .expect("prepared battle");

    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    let mut self_break_hits = 0_usize;
    let mut self_break_total_loss = 0_u32;
    let peacock_max_hp = unit_by_id(&battle.snapshot(), "enemy.peacock").max_hp;

    for _ in 0..25 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Skill)
            .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
            .cloned()
            .unwrap();
        let before = battle.events().len();
        battle.apply(&cmd).expect("apply");
        for ev in &battle.events()[before..] {
            if let EventKind::Damage {
                kind: DamageKind::Additional,
                hp_loss,
                ..
            } = ev.kind
                && ev.source_id.as_deref() == Some("enemy.peacock")
                && ev.target_id.as_deref() == Some("enemy.peacock")
            {
                self_break_hits += 1;
                self_break_total_loss += hp_loss;
            }
        }
        if self_break_hits > 0 {
            break;
        }
    }

    assert_eq!(
        self_break_hits, 4,
        "Breaking Colorful Peacock after 1 Colorful turn (6 -> 4 pigments) must trigger 4 ColorBreak self-damage hits"
    );
    let expected_per_hit = (u64::from(peacock_max_hp) * 300 / 10_000) as u32;
    assert_eq!(
        self_break_total_loss,
        expected_per_hit * 4,
        "Each ColorBreak hit must deal exact 3% Max HP self-damage"
    );
}

#[test]
fn dawn_ranger_5013040_ai_cycle_hit_splits_shield_own_element_advance_and_retreat() {
    // 5013040 破晓战队•苍翼 (Quantum):
    // Turn 1 (2 actions): Skill01 (1 hit ST) -> Skill02 (5-hit Blast)
    // Turn 2 (2 actions): Skill02 (5-hit Blast) -> Skill03 (Shield: locks toughness, CC immune, 1 action/turn)
    // While Shielded:
    // - Quantum hit from Seele advances Ranger 100% immediately -> Skill04 (10-hit ST)
    // - After 7 total attacks -> advances Ranger 100% -> Skill05 破晓退散 (clears Shield, +30% Vuln & -40% Quantum RES 2T)
    let prepared = PreparedBattle::official_encounter(
        &[
            seele("ally.seele", 160_000_000, 100_000, 10),
            welt("ally.welt", 150_000_000, 100_000, 10),
            arlan("ally.arlan", 140_000_000, 100_000, 10),
        ],
        &[vec![enemy("enemy.ranger", "5013040", 80)]],
        5,
        3,
    )
    .expect("prepared battle");

    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    let mut saw_shield_on = false;
    let mut saw_10_hit_skill04 = false;
    let mut saw_5_hit_blast_hits_on_primary = false;
    let mut saw_retreat_shield_off = false;
    let mut saw_retreat_vuln = false;
    let mut shielded_toughness_stayed_locked = false;

    for _ in 0..40 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let actor_id = legal[0].actor_id.clone();
        // While Shielded, use Welt (Imaginary weakness!) to verify toughness stays locked AND Seele (Quantum) to trigger 100% advance.
        let cmd = choose_action(&battle, &actor_id, Action::Basic, Some("enemy.ranger"));
        let toughness_before = unit_by_id(&battle.snapshot(), "enemy.ranger").toughness;
        let before = battle.events().len();
        battle.apply(&cmd).expect("apply");
        let slice = &battle.events()[before..];

        if saw_shield_on && !saw_retreat_shield_off && actor_id == "ally.welt" {
            let toughness_after = unit_by_id(&battle.snapshot(), "enemy.ranger").toughness;
            if toughness_before > 0 && toughness_after == toughness_before {
                shielded_toughness_stayed_locked = true;
            }
        }

        // Count hits per EnemyAttack action from enemy.ranger
        let mut current_attack_hits_by_target: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        for ev in slice {
            match ev.kind {
                EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    if ev.source_id.as_deref() == Some("enemy.ranger") =>
                {
                    saw_shield_on = true;
                }
                EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    if ev.source_id.as_deref() == Some("enemy.ranger") =>
                {
                    saw_retreat_shield_off = true;
                }
                EventKind::StatusApplied(StatusKind::Vulnerability)
                    if ev.source_id.as_deref() == Some("enemy.ranger")
                        && ev.target_id.as_deref() == Some("enemy.ranger") =>
                {
                    saw_retreat_vuln = true;
                }
                EventKind::EnemyAttack if ev.source_id.as_deref() == Some("enemy.ranger") => {
                    if current_attack_hits_by_target.values().any(|&c| c == 5) {
                        saw_5_hit_blast_hits_on_primary = true;
                    }
                    if current_attack_hits_by_target.values().any(|&c| c == 10) {
                        saw_10_hit_skill04 = true;
                    }
                    current_attack_hits_by_target.clear();
                }
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    ..
                } if ev.source_id.as_deref() == Some("enemy.ranger") => {
                    if let Some(tid) = &ev.target_id {
                        *current_attack_hits_by_target
                            .entry(tid.clone())
                            .or_default() += 1;
                    }
                }
                _ => {}
            }
        }
        if current_attack_hits_by_target.values().any(|&c| c == 5) {
            saw_5_hit_blast_hits_on_primary = true;
        }
        if current_attack_hits_by_target.values().any(|&c| c == 10) {
            saw_10_hit_skill04 = true;
        }
        if saw_retreat_shield_off && saw_retreat_vuln && saw_10_hit_skill04 {
            break;
        }
    }

    assert!(
        saw_5_hit_blast_hits_on_primary,
        "Skill02 破晓飞轮 must deal 5 split hits per target"
    );
    assert!(
        saw_shield_on,
        "Turn 2 Action 2 must activate Skill03 破晓意志"
    );
    assert!(
        shielded_toughness_stayed_locked,
        "Shielded Dawn Ranger must lock toughness even against weakness hits"
    );
    assert!(
        saw_10_hit_skill04,
        "Shielded Dawn Ranger must cast 10-hit Skill04 破晓剑影舞"
    );
    assert!(
        saw_retreat_shield_off && saw_retreat_vuln,
        "After 7 attacks, Dawn Ranger must cast Skill05 破晓退散 removing Shield and applying Vulnerability"
    );
}

#[test]
fn dawn_ranger_variants_5013050_5013060_5013070_all_run_cleanly() {
    for (id, ally) in [
        ("5013050", hook("ally.own", 150_000_000, 100_000, 10)),
        ("5013060", welt("ally.own", 150_000_000, 100_000, 10)),
        ("5013070", yao_guang("ally.own", 150_000_000, 100_000, 10)),
    ] {
        let prepared = PreparedBattle::official_encounter(
            &[ally, arlan("ally.2", 140_000_000, 100_000, 10)],
            &[vec![enemy("enemy.ranger", id, 80)]],
            17,
            3,
        )
        .unwrap_or_else(|err| panic!("failed to prepare {id}: {err:?}"));
        let mut battle = Battle::start(&prepared, LogMode::Detailed);
        let mut saw_shield = false;
        let mut saw_retreat = false;
        for _ in 0..35 {
            if battle.outcome() != Outcome::Ongoing {
                break;
            }
            let cmd = battle.legal_actions()[0].clone();
            let before = battle.events().len();
            battle.apply(&cmd).expect("apply");
            for ev in &battle.events()[before..] {
                if ev.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    && ev.source_id.as_deref() == Some("enemy.ranger")
                {
                    saw_shield = true;
                }
                if ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                    && ev.source_id.as_deref() == Some("enemy.ranger")
                {
                    saw_retreat = true;
                }
            }
            if saw_retreat {
                break;
            }
        }
        assert!(saw_shield, "Ranger {id} must enter Shield");
        assert!(saw_retreat, "Ranger {id} must exit Shield via Skill05");
    }
}

#[test]
fn batch17_log_mode_off_matches_detailed_deterministically() {
    let run = |mode: LogMode| -> (Snapshot, Outcome) {
        let prepared = PreparedBattle::official_encounter(
            &[
                yao_guang("ally.yg", 140_000_000, 100_000, 400),
                hook("ally.hook", 130_000_000, 100_000, 400),
                seele("ally.seele", 125_000_000, 100_000, 400),
                welt("ally.welt", 120_000_000, 100_000, 400),
            ],
            &[vec![
                enemy("enemy.rock", "5013010", 80),
                enemy("enemy.peacock", "5013030", 80),
                enemy("enemy.ranger", "5013040", 80),
            ]],
            42,
            3,
        )
        .expect("prepared battle");
        let mut battle = Battle::start(&prepared, mode);
        for _ in 0..30 {
            if battle.outcome() != Outcome::Ongoing {
                break;
            }
            let cmd = battle.legal_actions()[0].clone();
            battle.apply(&cmd).expect("apply");
        }
        let snap = battle.snapshot();
        let outcome = battle.outcome();
        (snap, outcome)
    };

    let (snap_off, out_off) = run(LogMode::Off);
    let (snap_det, out_det) = run(LogMode::Detailed);
    assert_eq!(
        snap_off, snap_det,
        "Snapshot must be identical across LogMode::Off vs Detailed"
    );
    assert_eq!(
        out_off, out_det,
        "Outcome must be identical across LogMode::Off vs Detailed"
    );
}
