//! Official enemy integration tests (batch20).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, DamageKind, Element, EventKind, LogMode,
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
            effect_hit_rate_bp: 0,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
            effect_resistance_bp: 0,
        },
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

fn hook_nuker(unit_id: &str, speed_micros: u64) -> OfficialCharacter {
    let mut c = hook(unit_id, speed_micros, 80_000, 90_000);
    c.stats.crit_rate_bp = 10_000;
    c.stats.crit_damage_bp = 80_000;
    c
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
            ("skill.100401".into(), vec![1.0]),
            ("skill.100402".into(), vec![0.72, 0.75, 0.10, 2.0]),
            ("skill.100403".into(), vec![1.5, 0.40, 0.10, 1.0]),
            ("skill.100404".into(), vec![0.60]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn official_enemy(unit_id: &str, enemy_id: &str, level: u16) -> OfficialEnemy {
    OfficialEnemy {
        unit_id: unit_id.into(),
        enemy_id: enemy_id.into(),
        level,
    }
}

fn unit<'a>(snap: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snap.units
        .iter()
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn step_action_on(battle: &mut Battle<'_>, action: Action, target_id: &str) {
    let legal = battle.legal_actions();
    let cmd = legal
        .iter()
        .find(|c| c.action == action && c.target_id.as_deref() == Some(target_id))
        .or_else(|| {
            legal
                .iter()
                .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(target_id))
        })
        .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
        .or_else(|| legal.first())
        .expect("legal action")
        .clone();
    battle.apply(&cmd).expect("apply action");
}

#[test]
fn batch20_bosses_are_registered_with_exact_4_7_0_stats() {
    for id in ["2004010", "2004020", "2024010", "2034010"] {
        assert!(
            supports_official_enemy(id),
            "expected batch 20 boss {id} to be verified"
        );
    }

    // 2004010 「星核猎手」卡芙卡: StanceBase 450 -> 150 toughness, Weak=[Phys, Wind, Imag], Thunder RES 40%.
    let kafka = official_enemy_stats("2004010", 80).expect("2004010 stats");
    assert_eq!(kafka.max_toughness, 150);
    assert!(kafka.weaknesses[Element::Physical.index()]);
    assert!(kafka.weaknesses[Element::Wind.index()]);
    assert!(kafka.weaknesses[Element::Imaginary.index()]);
    assert_eq!(kafka.resist_bp[Element::Thunder.index()], 4_000);
    assert_eq!(kafka.resist_bp[Element::Fire.index()], 2_000);

    // 2004020 云骑骁卫•彦卿: StanceBase 480 -> 160 toughness, Weak=[Thunder, Wind, Imag], Ice RES 40%.
    let yanqing = official_enemy_stats("2004020", 80).expect("2004020 stats");
    assert_eq!(yanqing.max_toughness, 160);
    assert!(yanqing.weaknesses[Element::Thunder.index()]);
    assert!(yanqing.weaknesses[Element::Wind.index()]);
    assert!(yanqing.weaknesses[Element::Imaginary.index()]);
    assert_eq!(yanqing.resist_bp[Element::Ice.index()], 4_000);

    // 2024010 丰饶玄鹿: StanceBase 420 -> 140 toughness, Weak=[Fire, Ice, Quantum], Thunder/Wind RES 40%.
    let deer = official_enemy_stats("2024010", 80).expect("2024010 stats");
    assert_eq!(deer.max_toughness, 140);
    assert!(deer.weaknesses[Element::Fire.index()]);
    assert!(deer.weaknesses[Element::Ice.index()]);
    assert!(deer.weaknesses[Element::Quantum.index()]);
    assert_eq!(deer.resist_bp[Element::Thunder.index()], 4_000);
    assert_eq!(deer.resist_bp[Element::Wind.index()], 4_000);

    // 2034010 步离战首•呼雷: StanceBase 720 -> 240 toughness, Weak=[Phys, Fire, Wind].
    let hoolay = official_enemy_stats("2034010", 80).expect("2034010 stats");
    assert_eq!(hoolay.max_toughness, 240);
    assert!(hoolay.weaknesses[Element::Physical.index()]);
    assert!(hoolay.weaknesses[Element::Fire.index()]);
    assert!(hoolay.weaknesses[Element::Wind.index()]);
    assert_eq!(hoolay.resist_bp[Element::Ice.index()], 2_000);
}

#[test]
fn kafka_2004010_phase_transition_shock_spirit_whisper_and_pursuit() {
    let team = vec![
        arlan("ally_a", 95_000_000, 30_000, 2_000),
        pela("ally_b", 90_000_000, 30_000, 2_000),
        welt("ally_c", 85_000_000, 30_000, 2_000),
    ];
    let prepared = PreparedBattle::official_encounter(
        &team,
        &[vec![official_enemy("kafka", "2004010", 80)]],
        7,
        3,
    )
    .expect("prepare Kafka battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);
    let mut saw_shock_dot = false;
    let mut saw_dominated = false;
    let mut saw_ally_attacked_ally = false;
    let mut saw_kafka_attack_count = 0usize;

    for _ in 0..8 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        step_action_on(&mut battle, Action::Basic, "kafka");
    }
    for ev in battle.events() {
        match ev.kind {
            EventKind::Damage {
                kind: DamageKind::DamageOverTime,
                ..
            } => saw_shock_dot = true,
            EventKind::StatusApplied(StatusKind::Taunt)
                if ev.source_id.as_deref() == Some("kafka") =>
            {
                saw_dominated = true;
            }
            EventKind::EnemyAttack => {
                if ev.source_id.as_deref() == Some("kafka") {
                    saw_kafka_attack_count += 1;
                } else if ev
                    .source_id
                    .as_deref()
                    .is_some_and(|a| a.starts_with("ally_"))
                    && ev
                        .target_id
                        .as_deref()
                        .is_some_and(|t| t.starts_with("ally_"))
                {
                    saw_ally_attacked_ally = true;
                }
            }
            _ => {}
        }
    }
    assert!(
        saw_shock_dot,
        "Kafka Skill01/02/03 should inflict & trigger Shock DoT"
    );
    assert!(
        saw_dominated,
        "Kafka Skill05 (Spirit Whisper) should inflict Dominated"
    );
    assert!(
        saw_ally_attacked_ally,
        "Dominated ally should attack a random teammate"
    );
    assert!(
        saw_kafka_attack_count >= 2,
        "Kafka should act multiple times with 2 actions/turn"
    );

    // Phase 1 -> Phase 2 boss transition verification.
    let p2_team = vec![hook_nuker("nuker", 160_000_000)];
    let prepared_p2 = PreparedBattle::official_encounter(
        &p2_team,
        &[vec![official_enemy("kafka", "2004010", 80)]],
        11,
        3,
    )
    .expect("prepare Kafka phase 2 test");
    let mut b2 = Battle::start(&prepared_p2, LogMode::Detailed);
    let max_hp = unit(&b2.snapshot(), "kafka").max_hp;
    step_action_on(&mut b2, Action::Skill, "kafka");
    assert_eq!(
        b2.outcome(),
        Outcome::Ongoing,
        "Kafka must transition to Phase 2 instead of dying in Phase 1"
    );
    let snap_p2 = b2.snapshot();
    assert_eq!(
        unit(&snap_p2, "kafka").hp,
        max_hp,
        "Phase 2 transition must restore full HP"
    );
    assert_eq!(
        unit(&snap_p2, "kafka").toughness,
        150,
        "Phase 2 transition must restore full Toughness"
    );
    step_action_on(&mut b2, Action::Skill, "kafka");
    assert_eq!(
        b2.outcome(),
        Outcome::Victory,
        "Defeating Kafka in Phase 2 must win the battle"
    );
}

#[test]
fn yanqing_2004020_sword_formation_weakness_lock_and_phase_transition() {
    let team = vec![
        arlan("arlan", 105_000_000, 50_000, 4_000),
        pela("pela", 102_000_000, 50_000, 4_000),
        welt("welt", 100_000_000, 50_000, 4_000),
    ];
    let prepared = PreparedBattle::official_encounter(
        &team,
        &[vec![official_enemy("yanqing", "2004020", 80)]],
        13,
        3,
    )
    .expect("prepare Yanqing battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut swords_summoned = false;
    for _ in 0..6 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let active_swords = snap
            .units
            .iter()
            .filter(|u| !u.is_ally && u.unit_id != "yanqing" && u.hp > 0)
            .count();
        if active_swords == 4 {
            swords_summoned = true;
            break;
        }
        step_action_on(&mut battle, Action::Basic, "yanqing");
    }
    assert!(
        swords_summoned,
        "Yanqing Turn 1 Action 2 should summon 4 Flying Swords"
    );

    // While Flying Swords are alive, Yanqing's weaknesses are locked.
    let toughness_before = unit(&battle.snapshot(), "yanqing").toughness;
    step_action_on(&mut battle, Action::Basic, "yanqing");
    assert_eq!(
        unit(&battle.snapshot(), "yanqing").toughness,
        toughness_before,
        "Yanqing toughness must remain locked while Flying Swords are alive"
    );

    // Destroy all 4 Flying Swords -> Yanqing unlocks weakness & takes 10% Max HP damage.
    let clear_team = vec![
        arlan("arlan", 105_000_000, 50_000, 80_000),
        pela("pela", 102_000_000, 50_000, 80_000),
        welt("welt", 100_000_000, 50_000, 80_000),
    ];
    let prepared_clear = PreparedBattle::official_encounter(
        &clear_team,
        &[vec![official_enemy("yanqing", "2004020", 80)]],
        19,
        3,
    )
    .expect("prepare Yanqing sword clear test");
    let mut b2 = Battle::start(&prepared_clear, LogMode::Detailed);
    let mut spawned = false;
    for _ in 0..8 {
        let snap = b2.snapshot();
        if snap
            .units
            .iter()
            .filter(|u| !u.is_ally && u.unit_id != "yanqing" && u.hp > 0)
            .count()
            == 4
        {
            spawned = true;
            break;
        }
        step_action_on(&mut b2, Action::Basic, "yanqing");
    }
    assert!(spawned, "Expected 4 Flying Swords to spawn");
    let yq_hp_before_clear = unit(&b2.snapshot(), "yanqing").hp;
    let mut saw_sword_break_additional_dmg = false;
    for _ in 0..12 {
        let snap = b2.snapshot();
        let live_sword = snap
            .units
            .iter()
            .find(|u| !u.is_ally && u.unit_id != "yanqing" && u.hp > 0)
            .map(|u| u.unit_id.clone());
        let Some(sword_id) = live_sword else {
            break;
        };
        let before = b2.events().len();
        step_action_on(&mut b2, Action::Basic, &sword_id);
        for ev in &b2.events()[before..] {
            if matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    ..
                }
            ) && ev.target_id.as_deref() == Some("yanqing")
            {
                saw_sword_break_additional_dmg = true;
            }
        }
    }
    assert!(
        saw_sword_break_additional_dmg,
        "Destroying all 4 Flying Swords must deal 10% Max HP Additional damage to Yanqing"
    );
    assert!(
        unit(&b2.snapshot(), "yanqing").hp < yq_hp_before_clear,
        "Yanqing HP should drop when Sword Formation breaks"
    );
    // Hit unlocked Yanqing with a weakness element (Arlan = Thunder / Welt = Imaginary).
    let t_before = unit(&b2.snapshot(), "yanqing").toughness;
    let mut reduced = false;
    for _ in 0..3 {
        step_action_on(&mut b2, Action::Basic, "yanqing");
        if unit(&b2.snapshot(), "yanqing").toughness < t_before {
            reduced = true;
            break;
        }
    }
    assert!(
        reduced,
        "Yanqing weakness must be unlocked after all Flying Swords are defeated"
    );
}

#[test]
fn abundant_ebon_deer_2024010_twigs_phase_transition_and_flamboyant_gore() {
    let team = vec![
        hook("hook", 110_000_000, 60_000, 1_500),
        arlan("arlan", 105_000_000, 60_000, 1_500),
        pela("pela", 100_000_000, 60_000, 1_500),
    ];
    let prepared = PreparedBattle::official_encounter(
        &team,
        &[vec![official_enemy("deer", "2024010", 80)]],
        23,
        3,
    )
    .expect("prepare Ebon Deer battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut saw_twig_summoned = false;
    let mut saw_outrage = false;
    for _ in 0..10 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let before = battle.events().len();
        let snap = battle.snapshot();
        if snap
            .units
            .iter()
            .any(|u| !u.is_ally && u.unit_id != "deer" && u.hp > 0)
        {
            saw_twig_summoned = true;
        }
        step_action_on(&mut battle, Action::Basic, "deer");
        for ev in &battle.events()[before..] {
            if matches!(ev.kind, EventKind::StatusApplied(StatusKind::Taunt)) {
                saw_outrage = true;
            }
        }
    }
    assert!(saw_twig_summoned, "Ebon Deer Phase 1 should summon Twigs");
    assert!(
        saw_outrage,
        "Twig of Wintry Wind (2022070) should inflict Outrage"
    );

    // Phase 1 -> Phase 2 transition + Flamboyant Gore (Skill08) ForceKilling Twigs.
    // Fast hook_nuker pushes Phase 1 -> Phase 2 on Turn 1 before deer acts; then hook targets non-fruit twigs (not deer or summon:6)
    // so Phase 2 deer and 2022100 survive long enough for 2022100 to grow 2 fruits and trigger Flamboyant Gore!
    let mut phase1_pusher = hook("hook", 160_000_000, 80_000, 60_000);
    phase1_pusher.stats.crit_rate_bp = 10_000;
    phase1_pusher.stats.crit_damage_bp = 15_000;
    let gore_team = vec![phase1_pusher, welt("welt", 85_000_000, 80_000, 500)];
    let prepared_gore = PreparedBattle::official_encounter(
        &gore_team,
        &[vec![official_enemy("deer", "2024010", 80)]],
        31,
        5,
    )
    .expect("prepare Ebon Deer Flamboyant Gore");
    let mut b3 = Battle::start(&prepared_gore, LogMode::Detailed);
    let max_deer_hp = unit(&b3.snapshot(), "deer").max_hp;
    // Turn 1: hook_nuker Skills deer to 0 HP -> triggers Phase 2 transition (restores full HP).
    step_action_on(&mut b3, Action::Skill, "deer");
    assert_eq!(
        b3.outcome(),
        Outcome::Ongoing,
        "Ebon Deer must transition to Phase 2 instead of dying in Phase 1"
    );
    assert_eq!(
        unit(&b3.snapshot(), "deer").hp,
        max_deer_hp,
        "Ebon Deer Phase 2 transition must restore full HP"
    );

    let mut saw_flamboyant_gore_kill = false;
    for _ in 0..24 {
        if b3.outcome() != Outcome::Ongoing {
            break;
        }
        let before = b3.events().len();
        let snap = b3.snapshot();
        let active_actor = snap.ordinary_actor_id.clone().unwrap_or_default();
        if active_actor == "hook" {
            // Avoid killing deer or 2022100 (deer:summon:4) while waiting for 2022100's 2nd fruit.
            let non_fruit = snap
                .units
                .iter()
                .find(|u| {
                    !u.is_ally && u.unit_id != "deer" && u.unit_id != "deer:summon:4" && u.hp > 0
                })
                .map(|u| u.unit_id.clone());
            step_action_on(
                &mut b3,
                Action::Basic,
                non_fruit.as_deref().unwrap_or("deer"),
            );
        } else {
            step_action_on(&mut b3, Action::Basic, "deer");
        }
        for ev in &b3.events()[before..] {
            if matches!(ev.kind, EventKind::UnitDefeated)
                && ev.source_id.as_deref() == Some("deer")
                && ev.target_id.as_deref() != Some("deer")
            {
                saw_flamboyant_gore_kill = true;
            }
        }
        if saw_flamboyant_gore_kill {
            break;
        }
    }
    assert!(
        saw_flamboyant_gore_kill,
        "Ebon Deer Phase 2 should trigger Flamboyant Gore (Skill08) and ForceKill its summoned Twigs"
    );
}

#[test]
fn hoolay_2034010_moon_rage_bloodlust_lupine_chase_and_phase_transition() {
    let team = vec![
        hook("hook", 95_000_000, 80_000, 2_000),
        pela("pela", 92_000_000, 80_000, 2_000),
        arlan("arlan", 90_000_000, 80_000, 2_000),
    ];
    let prepared = PreparedBattle::official_encounter(
        &team,
        &[vec![official_enemy("hoolay", "2034010", 80)]],
        37,
        3,
    )
    .expect("prepare Hoolay battle");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut saw_wolves_summoned = false;
    let mut saw_moon_rage = false;
    for _ in 0..16 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let before = battle.events().len();
        let snap = battle.snapshot();
        if snap
            .units
            .iter()
            .any(|u| !u.is_ally && u.unit_id != "hoolay" && u.hp > 0)
        {
            saw_wolves_summoned = true;
        }
        step_action_on(&mut battle, Action::Basic, "hoolay");
        for ev in &battle.events()[before..] {
            if matches!(ev.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
                && ev.target_id.as_deref() == Some("hoolay")
            {
                saw_moon_rage = true;
            }
        }
        if saw_wolves_summoned && saw_moon_rage {
            break;
        }
    }
    assert!(
        saw_wolves_summoned,
        "Hoolay should summon Borisin wolves (2032010 / 2032020)"
    );
    assert!(
        saw_moon_rage,
        "Hoolay should enter Moon Rage after 6 Borisin attacks"
    );

    // Phase 1 -> Phase 2 & final defeat ForceKilling wolves.
    let p2_team = vec![hook_nuker("nuker", 250_000_000)];
    let prepared_p2 = PreparedBattle::official_encounter(
        &p2_team,
        &[vec![official_enemy("hoolay", "2034010", 80)]],
        41,
        3,
    )
    .expect("prepare Hoolay Phase 2");
    let mut b2 = Battle::start(&prepared_p2, LogMode::Detailed);
    // Kill Phase 1 -> transitions to Phase 2 and summons wolves.
    for _ in 0..3 {
        let hp_before = unit(&b2.snapshot(), "hoolay").hp;
        step_action_on(&mut b2, Action::Skill, "hoolay");
        if unit(&b2.snapshot(), "hoolay").hp >= hp_before {
            break;
        }
    }
    assert_eq!(
        b2.outcome(),
        Outcome::Ongoing,
        "Hoolay must transition to Phase 2 instead of dying in Phase 1"
    );
    let saw_phase2_wolf_turns = b2.events().iter().any(|ev| {
        matches!(ev.kind, EventKind::TurnStarted)
            && ev
                .source_id
                .as_deref()
                .is_some_and(|id| id.starts_with("hoolay:summon:"))
    });
    assert!(
        saw_phase2_wolf_turns,
        "Hoolay Phase 2 entry should summon Borisin wolves"
    );
    for _ in 0..4 {
        if b2.outcome() != Outcome::Ongoing {
            break;
        }
        step_action_on(&mut b2, Action::Skill, "hoolay");
    }
    assert_eq!(
        b2.outcome(),
        Outcome::Victory,
        "Defeating Hoolay in Phase 2 must ForceKill wolves and win the battle"
    );
}

#[test]
fn batch20_log_mode_off_vs_detailed_determinism() {
    let team = vec![
        arlan("a1", 105_000_000, 40_000, 3_000),
        pela("a2", 100_000_000, 40_000, 3_000),
        hook("a3", 95_000_000, 40_000, 3_000),
        welt("a4", 90_000_000, 40_000, 3_000),
    ];
    for (idx, enemy_id) in ["2004010", "2004020", "2024010", "2034010"]
        .into_iter()
        .enumerate()
    {
        let seed = 2000 + idx as u32;
        let prepared = PreparedBattle::official_encounter(
            &team,
            &[vec![official_enemy("boss", enemy_id, 80)]],
            seed,
            3,
        )
        .unwrap_or_else(|e| panic!("prepare {enemy_id}: {e:?}"));

        let mut off = Battle::start(&prepared, LogMode::Off);
        let mut detailed = Battle::start(&prepared, LogMode::Detailed);

        for step in 0..12 {
            assert_eq!(
                off.outcome(),
                detailed.outcome(),
                "{enemy_id} outcome mismatch at step {step}"
            );
            if off.outcome() != Outcome::Ongoing {
                break;
            }
            let s_off = off.snapshot();
            let s_det = detailed.snapshot();
            assert_eq!(
                s_off.ordinary_actor_id, s_det.ordinary_actor_id,
                "{enemy_id} active_actor mismatch at step {step}"
            );
            assert_eq!(
                s_off.av_micros, s_det.av_micros,
                "{enemy_id} AV mismatch at step {step}"
            );
            step_action_on(&mut off, Action::Basic, "boss");
            step_action_on(&mut detailed, Action::Basic, "boss");
        }

        assert_eq!(
            off.snapshot().units,
            detailed.snapshot().units,
            "{enemy_id} final unit snapshots diverged between LogMode::Off and LogMode::Detailed"
        );
    }
}
