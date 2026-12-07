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
            effect_hit_rate_bp: 20_000,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
            effect_resistance_bp: 0,
        },
        skill_parameters: [
            ("skill.110901".into(), vec![1.0]),
            ("skill.110902".into(), vec![2.4, 1.0, 2.0, 0.65]),
            ("skill.110903".into(), vec![4.0]),
            ("skill.110904".into(), vec![1.0, 5.0]),
            ("skill.110909".into(), vec![2.8, 1.0, 2.0, 0.65, 0.8]),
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

fn natasha(unit_id: &str, speed_micros: u64, hp: u32, cleanse: bool) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "natasha.abundance".into(),
        combat_type: CombatType {
            path: CombatPath::Abundance,
            element: Element::Physical,
        },
        energy_capacity: 90,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack: 1_000,
            base_attack: 1_000,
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
            ("skill.110501".into(), vec![1.0]),
            ("skill.110502".into(), vec![0.105, 0.072, 2.0, 280.0, 192.0]),
            ("skill.110503".into(), vec![0.138, 368.0]),
            ("skill.110504".into(), vec![0.3, 0.5]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: if cleanse {
            vec!["trace.1105101".into()]
        } else {
            Vec::new()
        },
    }
}

fn enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|entry| entry.unit_id == id)
        .expect("unit in snapshot")
}

#[test]
fn batch7_enemies_supported_prepare_and_match_log_off_deterministically() {
    let batch7_ids = [
        "1002020", // 流浪者
        "1002030", // 银鬃炮手
        "1012020", // 自动机兵•蜘蛛
        "8001030", // 无想面具
        "2022010", // 魔阴身士卒
        "2022020", // 「药王秘传」内丹士
        "2022110", // 魔阴武弁
    ];
    for id in batch7_ids {
        assert!(
            supports_official_enemy(id),
            "Batch 7 enemy {id} must be supported"
        );
        let stats = official_enemy_stats(id, 80)
            .unwrap_or_else(|error| panic!("enemy {id} stats failed: {error}"));
        assert!(stats.hp > 0 && stats.attack > 0 && stats.max_toughness > 0);
        let plan = PreparedBattle::official_encounter(
            &[arlan("ally.arlan", 100_000_000, 30_000, 1_500)],
            &[vec![enemy("enemy.one", id, 80)]],
            7,
            3,
        )
        .unwrap_or_else(|error| panic!("enemy {id} failed to prepare: {error}"));
        let detailed = Battle::start(&plan, LogMode::Detailed);
        let silent = Battle::start(&plan, LogMode::Off);
        assert_eq!(detailed.outcome(), Outcome::Ongoing);
        assert_eq!(detailed.snapshot(), silent.snapshot());
    }
}

#[test]
fn vagrant_inspires_teammate_with_atk_buff_and_advance_and_falls_back_when_alone() {
    // Baseline: solo Flamespawn (8001010) attacks once for unbuffed damage.
    let baseline_plan = PreparedBattle::official_encounter(
        &[arlan("ally.tank", 40_000_000, 50_000, 100)],
        &[vec![enemy("enemy.flame", "8001010", 80)]],
        3,
        3,
    )
    .unwrap();
    let baseline = Battle::start(&baseline_plan, LogMode::Detailed);
    let unbuffed_hit = baseline
        .events()
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.flame") => Some(amount),
            _ => None,
        })
        .expect("baseline Flamespawn hit");

    // Part 1: Vagrant (1002020, 100 SPD) + Flamespawn (8001010, 83 SPD):
    // Turn 1 Vagrant uses Skill02 (鼓舞): grants +30% ATK (2t) + 100% Action Advance to Flamespawn.
    // Flamespawn acts immediately right after Vagrant with ~1.3x damage!
    // Turn 2 Vagrant is on CD (CD=2) -> uses Skill01 (铲击, Physical 250%, SP 10).
    let team_plan = PreparedBattle::official_encounter(
        &[arlan("ally.tank", 40_000_000, 50_000, 100)],
        &[vec![
            enemy("enemy.vagrant", "1002020", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        3,
        3,
    )
    .unwrap();
    let battle = Battle::start(&team_plan, LogMode::Detailed);
    let inspire_idx = battle
        .events()
        .iter()
        .position(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && event.source_id.as_deref() == Some("enemy.vagrant")
                && event.target_id.as_deref() == Some("enemy.flame")
        })
        .expect("Vagrant must inspire non-1002020 teammate on Turn 1");
    let flame_turn_after = battle.events()[inspire_idx..]
        .iter()
        .find(|event| event.kind == EventKind::TurnStarted)
        .expect("turn started after Inspire");
    assert_eq!(
        flame_turn_after.source_id.as_deref(),
        Some("enemy.flame"),
        "Inspired teammate must act immediately via 100% Action Advance"
    );
    let buffed_hit = battle.events()[inspire_idx..]
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.flame") => Some(amount),
            _ => None,
        })
        .expect("buffed Flamespawn hit");
    assert!(
        buffed_hit >= unbuffed_hit * 129 / 100 && buffed_hit <= unbuffed_hit * 131 / 100,
        "Vagrant Inspire must raise teammate ATK by 30% (unbuffed={unbuffed_hit}, buffed={buffed_hit})"
    );
    assert!(
        battle.events().iter().any(|event| {
            event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.vagrant")
        }),
        "Vagrant must fall back to Skill01 (铲击) while Skill02 is on cooldown"
    );

    // Part 2: Two Vagrants (1002020) cannot inspire each other (MonsterIDList exclude 1002020) and fall back to Skill01.
    let duo_plan = PreparedBattle::official_encounter(
        &[arlan("ally.tank", 40_000_000, 50_000, 100)],
        &[vec![
            enemy("enemy.v1", "1002020", 80),
            enemy("enemy.v2", "1002020", 80),
        ]],
        5,
        3,
    )
    .unwrap();
    let duo = Battle::start(&duo_plan, LogMode::Detailed);
    assert!(
        !duo.events()
            .iter()
            .any(|event| event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)),
        "Vagrant must not inspire another Vagrant (1002020)"
    );
    let v1_attacks = duo
        .events()
        .iter()
        .filter(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.v1")
        })
        .count();
    assert!(
        v1_attacks >= 1,
        "Alone/duo Vagrant must attack with Skill01"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn silvermane_cannoneer_supporting_fire_triggers_blast_and_clears_on_break_or_death() {
    // Part 1: On wave start, Cannoneer (1002030) links Flamespawn (8001010).
    // When Flamespawn attacks the center ally (slot 1), Cannoneer immediately fires SkillP01 Blast
    // (Physical 220% main / 150% adjacent, SP 12 each) and consumes the link.
    let plan = PreparedBattle::official_encounter(
        &[
            herta("ally.left", 40_000_000, 50_000, 100),
            arlan("ally.mid", 40_000_000, 50_000, 100),
            hook("ally.right", 40_000_000, 50_000, 100),
        ],
        &[vec![
            enemy("enemy.cannoneer", "1002030", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        1,
        3,
    )
    .unwrap();
    let battle = Battle::start(&plan, LogMode::Detailed);
    assert!(
        battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && event.source_id.as_deref() == Some("enemy.cannoneer")
                && event.target_id.as_deref() == Some("enemy.flame")
        }),
        "Cannoneer must link teammate with Supporting Fire on wave start"
    );
    // Find Flamespawn's first EnemyAttack and confirm Cannoneer immediately follows with a Blast EnemyAttack.
    let flame_atk_idx = battle
        .events()
        .iter()
        .position(|event| {
            event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.flame")
        })
        .expect("Flamespawn attack");
    let flame_target = battle.events()[flame_atk_idx]
        .target_id
        .as_deref()
        .expect("Flamespawn target");
    let followup_idx = battle.events()[flame_atk_idx + 1..]
        .iter()
        .position(|event| {
            event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.cannoneer")
                && event.target_id.as_deref() == Some(flame_target)
        })
        .expect("Cannoneer must immediately fire Supporting Fire on Flamespawn's target");
    let followup_abs = flame_atk_idx + 1 + followup_idx;
    let followup_slice = &battle.events()[followup_abs..];
    let next_turn = followup_slice
        .iter()
        .position(|event| event.kind == EventKind::TurnStarted)
        .unwrap_or(followup_slice.len());
    let followup_hits: Vec<_> = followup_slice[..next_turn]
        .iter()
        .filter_map(|event| match event.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if event.source_id.as_deref() == Some("enemy.cannoneer") => {
                Some((event.target_id.as_deref().unwrap_or(""), amount))
            }
            _ => None,
        })
        .collect();
    assert!(
        followup_hits.len() >= 2,
        "Supporting Fire must be a Blast hitting main + adjacent target(s), got {followup_hits:?}"
    );
    let main_dmg = followup_hits
        .iter()
        .find(|(t, _)| *t == flame_target)
        .map(|(_, d)| *d)
        .expect("main hit");
    let adj_dmg = followup_hits
        .iter()
        .find(|(t, _)| *t != flame_target)
        .map(|(_, d)| *d)
        .expect("adjacent hit");
    // 220% main vs 150% adjacent -> ratio ~ 1.467
    assert!(
        main_dmg * 100 / adj_dmg >= 145 && main_dmg * 100 / adj_dmg <= 149,
        "Supporting Fire Blast ratio must match 220%/150% (main={main_dmg}, adj={adj_dmg})"
    );
    let energy_gain = followup_slice[..next_turn]
        .iter()
        .find_map(|event| match event.kind {
            EventKind::Energy {
                before_milli,
                after_milli,
            } if event.source_id.as_deref() == Some("enemy.cannoneer")
                && event.target_id.as_deref() == Some(flame_target) =>
            {
                Some(after_milli - before_milli)
            }
            _ => None,
        })
        .expect("Supporting Fire energy gain");
    assert_eq!(
        energy_gain, 12_000,
        "Supporting Fire SkillP01 must grant 12_000 energy (spHitBase=12)"
    );

    // Part 2: Breaking Cannoneer (Ice-weak, 30 toughness) clears Supporting Fire link,
    // so Flamespawn's subsequent attack does NOT trigger Cannoneer follow-up!
    let break_plan = PreparedBattle::official_encounter(
        &[
            pela("ally.pela", 300_000_000, 50_000, 200),
            herta("ally.herta", 290_000_000, 50_000, 200),
            arlan("ally.tank", 40_000_000, 50_000, 100),
        ],
        &[vec![
            enemy("enemy.cannoneer", "1002030", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        7,
        3,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);
    // Pela Skill (20 Ice toughness) + Herta Basic (10 Ice toughness) = 30 toughness -> breaks Cannoneer!
    for (actor, action) in [("ally.pela", Action::Skill), ("ally.herta", Action::Basic)] {
        let di = break_battle.snapshot().decision_index;
        break_battle
            .apply(&Command {
                decision_index: di,
                actor_id: actor.into(),
                action,
                target_id: Some("enemy.cannoneer".into()),
            })
            .unwrap();
    }
    assert_eq!(
        unit(&break_battle.snapshot(), "enemy.cannoneer").toughness,
        0,
        "Cannoneer must be weakness broken"
    );
    assert!(
        break_battle.events().iter().any(|event| {
            event.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
                && event.source_id.as_deref() == Some("enemy.cannoneer")
                && event.target_id.as_deref() == Some("enemy.cannoneer")
        }),
        "Breaking Cannoneer must clear its Supporting Fire link"
    );
    // Advance until Flamespawn acts; Cannoneer must NOT fire Supporting Fire during Flamespawn's turn.
    while !break_battle.events().iter().any(|event| {
        event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.flame")
    }) {
        let snap = break_battle.snapshot();
        let actor = snap.ordinary_actor_id.clone().expect("ordinary actor");
        break_battle
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.flame".into()),
            })
            .unwrap();
    }
    let flame_turn_start = break_battle
        .events()
        .iter()
        .position(|event| {
            event.kind == EventKind::TurnStarted
                && event.source_id.as_deref() == Some("enemy.flame")
        })
        .expect("Flamespawn turn start");
    let flame_turn_slice = &break_battle.events()[flame_turn_start + 1..];
    let flame_turn_end = flame_turn_slice
        .iter()
        .position(|event| event.kind == EventKind::TurnStarted)
        .unwrap_or(flame_turn_slice.len());
    let cannoneer_followups_during_flame_turn = flame_turn_slice[..flame_turn_end]
        .iter()
        .filter(|event| {
            event.kind == EventKind::EnemyAttack
                && event.source_id.as_deref() == Some("enemy.cannoneer")
        })
        .count();
    assert_eq!(
        cannoneer_followups_during_flame_turn, 0,
        "Broken Cannoneer must clear Supporting Fire and not fire follow-up during Flamespawn's turn"
    );
}

#[test]
fn automaton_spider_self_destruct_sequence_and_deathrattle_chain_explosion() {
    // Part 1: Full 3-turn sequence: Skill01 (冲撞) -> Skill02 (定时模块 Charge) -> Skill03 (自爆模块 Fire Blast 500% + self-KO).
    // Self-Destruct removes Initiate first, so adjacent Frostspawn takes NO Chain Explosion damage and ally gets NO kill energy!
    let seq_plan = PreparedBattle::official_encounter(
        &[
            herta("ally.left", 30_000_000, 80_000, 100),
            arlan("ally.mid", 30_000_000, 80_000, 100),
            hook("ally.right", 30_000_000, 80_000, 100),
        ],
        &[vec![
            enemy("enemy.spider", "1012020", 80),
            enemy("enemy.frost", "8001020", 80), // Fire-weak adjacent enemy
        ]],
        2,
        3,
    )
    .unwrap();
    let mut seq_battle = Battle::start(&seq_plan, LogMode::Detailed);
    let frost_max_hp = unit(&seq_battle.snapshot(), "enemy.frost").max_hp;
    // Advance until Spider completes its 3rd turn and self-destructs.
    while seq_battle.outcome() == Outcome::Ongoing
        && unit(&seq_battle.snapshot(), "enemy.spider").hp > 0
    {
        let snap = seq_battle.snapshot();
        let actor = snap.ordinary_actor_id.clone().expect("ordinary actor");
        seq_battle
            .apply(&Command {
                decision_index: snap.decision_index,
                actor_id: actor,
                action: Action::Basic,
                target_id: Some("enemy.frost".into()),
            })
            .unwrap();
    }
    let after = seq_battle.snapshot();
    assert_eq!(
        unit(&after, "enemy.spider").hp,
        0,
        "Spider must self-KO on Turn 3 via Skill03 Self-Destruct"
    );
    assert!(
        seq_battle.events().iter().any(|event| {
            event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                && event.source_id.as_deref() == Some("enemy.spider")
        }),
        "Spider must enter Charge state on Turn 2"
    );
    assert!(
        seq_battle.events().iter().any(|event| {
            event.kind == EventKind::UnitDefeated
                && event.source_id.as_deref() == Some("enemy.spider")
                && event.target_id.as_deref() == Some("enemy.spider")
        }),
        "Spider Self-Destruct must attribute defeat to itself (no player kill energy)"
    );
    assert!(
        !seq_battle.events().iter().any(|event| {
            matches!(event.kind, EventKind::Damage { .. })
                && event.source_id.as_deref() == Some("enemy.spider")
                && event.target_id.as_deref() == Some("enemy.frost")
        }),
        "Self-Destruct must NOT trigger Chain Explosion deathrattle on adjacent enemy (frost max_hp={frost_max_hp})"
    );

    // Part 2: Defeating Spider BEFORE Self-Destruct triggers Deathrattle 毁灭连锁:
    // Fire 120% Spider Max HP + 20 Fire Toughness to ADJACENT enemies only (left & right), NOT non-adjacent slot 3!
    let boom_plan = PreparedBattle::official_encounter(
        &[arlan("ally.nuke", 250_000_000, 40_000, 90_000)],
        &[vec![
            enemy("enemy.left_fireweak", "1002020", 80), // Fire-weak, 20 toughness -> broken by 20 Fire toughness!
            enemy("enemy.spider", "1012020", 80),
            enemy("enemy.right_nofire", "8001010", 80), // NOT Fire-weak, 10 toughness -> keeps toughness!
            enemy("enemy.far_fireweak", "8001020", 80), // Non-adjacent -> untouched!
        ]],
        3,
        3,
    )
    .unwrap();
    let mut boom_battle = Battle::start(&boom_plan, LogMode::Detailed);
    let left_hp_before = unit(&boom_battle.snapshot(), "enemy.left_fireweak").hp;
    let right_hp_before = unit(&boom_battle.snapshot(), "enemy.right_nofire").hp;
    let far_hp_before = unit(&boom_battle.snapshot(), "enemy.far_fireweak").hp;

    boom_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.nuke".into(),
            action: Action::Basic,
            target_id: Some("enemy.spider".into()),
        })
        .unwrap();

    let snap = boom_battle.snapshot();
    assert_eq!(unit(&snap, "enemy.spider").hp, 0);
    assert!(
        unit(&snap, "enemy.left_fireweak").hp < left_hp_before,
        "Chain Explosion must damage left adjacent enemy"
    );
    assert_eq!(
        unit(&snap, "enemy.left_fireweak").toughness,
        0,
        "Chain Explosion 20 Fire toughness must break Fire-weak adjacent Vagrant (20 max toughness)"
    );
    assert!(
        unit(&snap, "enemy.right_nofire").hp < right_hp_before,
        "Chain Explosion must damage right adjacent enemy"
    );
    assert_eq!(
        unit(&snap, "enemy.right_nofire").toughness,
        10,
        "Chain Explosion Fire toughness must not reduce non-Fire-weak Flamespawn toughness"
    );
    assert_eq!(
        unit(&snap, "enemy.far_fireweak").hp,
        far_hp_before,
        "Chain Explosion must NOT hit non-adjacent enemy"
    );
    assert_eq!(
        unit(&snap, "enemy.far_fireweak").toughness,
        10,
        "Chain Explosion must NOT reduce toughness of non-adjacent enemy"
    );
}

#[test]
fn mask_of_no_thought_buffs_all_enemies_falls_back_alone_and_deathrattle_grants_energy() {
    // Part 1: Mask (8001030) with teammate alternates Skill02 (聚焦充能: AllTeamMember +30% ATK 2t) -> Skill01 (虹彩光束).
    let team_plan = PreparedBattle::official_encounter(
        &[arlan("ally.tank", 30_000_000, 60_000, 100)],
        &[vec![
            enemy("enemy.mask", "8001030", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        4,
        3,
    )
    .unwrap();
    let team_battle = Battle::start(&team_plan, LogMode::Detailed);
    for target in ["enemy.mask", "enemy.flame"] {
        assert!(
            team_battle.events().iter().any(|event| {
                event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
                    && event.source_id.as_deref() == Some("enemy.mask")
                    && event.target_id.as_deref() == Some(target)
            }),
            "Mask Skill02 must buff all living enemies including {target}"
        );
    }
    assert!(
        team_battle.events().iter().any(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.mask")
        }),
        "Mask must alternate to Skill01 on Turn 2"
    );

    // Part 2: Alone Mask falls back to Skill01 directly (never uses Skill02).
    let solo_plan = PreparedBattle::official_encounter(
        &[arlan("ally.tank", 40_000_000, 60_000, 100)],
        &[vec![enemy("enemy.mask", "8001030", 80)]],
        4,
        3,
    )
    .unwrap();
    let solo_battle = Battle::start(&solo_plan, LogMode::Detailed);
    assert!(
        !solo_battle
            .events()
            .iter()
            .any(|event| event.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)),
        "Alone Mask must not cast Skill02 team ATK buff"
    );
    assert!(
        solo_battle.events().iter().any(|event| {
            event.kind == EventKind::EnemyAttack && event.source_id.as_deref() == Some("enemy.mask")
        }),
        "Alone Mask must attack with Skill01 on Turn 1"
    );

    // Part 3: Deathrattle 能量涌泄 grants 15_000 Energy to ALL living party units on death.
    let energy_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.killer", 250_000_000, 40_000, 90_000),
            natasha("ally.bystander", 100_000_000, 40_000, false),
            hook("ally.bystander2", 90_000_000, 40_000, 1_000),
        ],
        &[vec![
            enemy("enemy.mask", "8001030", 80),
            enemy("enemy.flame", "8001010", 80),
        ]],
        5,
        3,
    )
    .unwrap();
    let mut energy_battle = Battle::start(&energy_plan, LogMode::Detailed);
    let killer_e_before = unit(&energy_battle.snapshot(), "ally.killer").energy_milli;
    let b1_e_before = unit(&energy_battle.snapshot(), "ally.bystander").energy_milli;
    let b2_e_before = unit(&energy_battle.snapshot(), "ally.bystander2").energy_milli;

    energy_battle
        .apply(&Command {
            decision_index: 0,
            actor_id: "ally.killer".into(),
            action: Action::Basic,
            target_id: Some("enemy.mask".into()),
        })
        .unwrap();

    let after = energy_battle.snapshot();
    assert_eq!(unit(&after, "enemy.mask").hp, 0);
    // Killer gets +20 Basic + 10 kill + 15 Energy Surge = +45_000
    assert_eq!(
        unit(&after, "ally.killer").energy_milli,
        killer_e_before + 20_000 + 10_000 + 15_000,
        "Killer must receive Basic + kill + 15_000 Energy Surge"
    );
    assert_eq!(
        unit(&after, "ally.bystander").energy_milli,
        b1_e_before + 15_000,
        "Living bystander 1 must receive 15_000 Energy Surge"
    );
    assert_eq!(
        unit(&after, "ally.bystander2").energy_milli,
        b2_e_before + 15_000,
        "Living bystander 2 must receive 15_000 Energy Surge"
    );
}

#[test]
#[expect(clippy::too_many_lines)]
fn mara_struck_soldier_wind_shear_rebirth_once_and_dispel_prevents_revival() {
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
#[expect(clippy::too_many_lines)]
fn internal_alchemist_marks_up_to_two_detonates_on_death_and_cleanse_avoids_blast() {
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
