//! Official enemy integration tests (batch22).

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
            effect_hit_rate_bp: 0,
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

fn natasha(unit_id: &str, speed_micros: u64, hp: u32, attack: u32) -> OfficialCharacter {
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
            ("skill.110501".into(), vec![1.0]),
            ("skill.110502".into(), vec![0.105, 0.072, 2.0, 280.0, 192.0]),
            ("skill.110503".into(), vec![0.138, 368.0]),
            ("skill.110504".into(), vec![0.3, 0.5]),
        ]
        .into(),
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

fn hook_nuker(unit_id: &str, speed_micros: u64) -> OfficialCharacter {
    let mut c = hook(unit_id, speed_micros, 80_000, 40_000);
    c.stats.crit_rate_bp = 10_000;
    c.stats.crit_damage_bp = 25_000;
    c
}

fn arlan_nuker(unit_id: &str, speed_micros: u64) -> OfficialCharacter {
    let mut c = arlan(unit_id, speed_micros, 80_000, 40_000);
    c.stats.crit_rate_bp = 10_000;
    c.stats.crit_damage_bp = 25_000;
    c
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

fn first_living_tomb(snapshot: &Snapshot) -> Option<&UnitSnapshot> {
    snapshot
        .units
        .iter()
        .find(|u| u.unit_id.starts_with("enemy.death:summon:") && u.hp > 0)
}

#[test]
fn batch22_penacony_bosses_are_registered_with_verified_470_stats() {
    assert!(supports_official_enemy("3014020"));
    assert!(supports_official_enemy("3024020"));

    let death = official_enemy_stats("3014020", 80).expect("3014020 stats");
    assert_eq!(death.max_toughness, 240);
    assert!(death.weaknesses[Element::Fire.index()]);
    assert!(death.weaknesses[Element::Wind.index()]);
    assert!(death.weaknesses[Element::Imaginary.index()]);

    let sam = official_enemy_stats("3024020", 80).expect("3024020 stats");
    assert_eq!(sam.max_toughness, 200);
    assert!(sam.weaknesses[Element::Thunder.index()]);
    assert!(sam.weaknesses[Element::Quantum.index()]);
    assert!(sam.weaknesses[Element::Imaginary.index()]);
}

#[test]
fn death_meme_phase1_sunset_captures_3rd_actor_and_tomb_release_restores_hp_and_energy() {
    let plan = PreparedBattle::official_encounter(
        &[
            pela("ally.pela", 105_000_000, 80_000, 500),
            welt("ally.welt", 104_000_000, 80_000, 500),
            hook_nuker("ally.hook", 103_000_000),
            natasha("ally.natasha", 102_000_000, 80_000, 500),
        ],
        &[vec![enemy("enemy.death", "3014020", 80)]],
        7,
        3,
    )
    .expect("3014020 encounter");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let mut tomb_id: Option<String> = None;
    let mut captive_id: Option<String> = None;

    for _ in 0..40 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        if let Some(tomb) = first_living_tomb(&snap) {
            tomb_id = Some(tomb.unit_id.clone());
            let order = battle.action_order();
            for id in ["ally.pela", "ally.welt", "ally.hook", "ally.natasha"] {
                let in_order = order.iter().any(|e| e.unit_id == id);
                if !in_order {
                    captive_id = Some(id.to_string());
                    break;
                }
            }
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.death"))
            .unwrap_or(&legal[0])
            .clone();
        battle.apply(&cmd).unwrap();
    }

    let tomb_id = tomb_id.expect("3014020 must summon 3012030 永眠墓碣 after 3 sunset stacks");
    let captive_id = captive_id.expect("captured ally must be departed from action order");

    // Attacking Tomb with high-ATK ally must NOT one-shot it (fixed 5 HP pips).
    let mut hits_to_kill = 0_u32;
    let mut tomb_defeated = false;
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        if unit(&snap, &tomb_id).hp == 0 {
            tomb_defeated = true;
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some(tomb_id.as_str()))
            .or_else(|| {
                legal
                    .iter()
                    .find(|c| c.target_id.as_deref() == Some(tomb_id.as_str()))
            })
            .unwrap_or(&legal[0])
            .clone();
        if cmd.target_id.as_deref() == Some(tomb_id.as_str()) {
            hits_to_kill += 1;
        }
        battle.apply(&cmd).unwrap();
        if unit(&battle.snapshot(), &tomb_id).hp == 0 {
            tomb_defeated = true;
            break;
        }
    }

    assert!(tomb_defeated, "永眠墓碣 must be defeatable by attacking it");
    assert!(
        hits_to_kill >= 2,
        "永眠墓碣 has 5 fixed HP pips and must survive a single high-ATK hit (took {hits_to_kill} hits)"
    );

    let after = battle.snapshot();
    assert!(
        battle
            .action_order()
            .iter()
            .any(|e| e.unit_id == captive_id),
        "defeating 永眠墓碣 must release captive {captive_id} back into action order"
    );
    let rescued = unit(&after, &captive_id);
    assert_eq!(
        rescued.energy_milli, rescued.max_energy_milli,
        "releasing captive from 永眠墓碣 must restore full energy"
    );
}

#[test]
fn death_meme_phase2_nightfall_restores_all_ally_energy_and_captures_locked_targets() {
    let plan = PreparedBattle::official_encounter(
        &[
            hook_nuker("ally.hook", 180_000_000),
            pela("ally.pela", 120_000_000, 80_000, 100),
            welt("ally.welt", 119_000_000, 80_000, 100),
            natasha("ally.natasha", 118_000_000, 80_000, 100),
        ],
        &[vec![enemy("enemy.death", "3014020", 80)]],
        7,
        3,
    )
    .expect("3014020 phase2 encounter");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let max_hp = unit(&battle.snapshot(), "enemy.death").max_hp;
    let mut transitioned = false;

    for _ in 0..30 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let before_hp = unit(&battle.snapshot(), "enemy.death").hp;
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| {
                c.actor_id == "ally.hook"
                    && matches!(c.action, Action::Skill | Action::Basic)
                    && c.target_id.as_deref() == Some("enemy.death")
            })
            .or_else(|| {
                legal.iter().find(|c| {
                    c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.death")
                })
            })
            .unwrap_or(&legal[0])
            .clone();
        battle.apply(&cmd).unwrap();
        let after_hp = unit(&battle.snapshot(), "enemy.death").hp;
        if before_hp < max_hp && after_hp == max_hp {
            transitioned = true;
            break;
        }
    }
    assert!(transitioned, "3014020 must transition to Phase 2 at 0 HP");

    let mut full_energy_restored = false;
    let mut two_tombs_summoned = false;

    for _ in 0..30 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let snap = battle.snapshot();
        let all_full = ["ally.hook", "ally.pela", "ally.welt", "ally.natasha"]
            .iter()
            .all(|id| {
                let u = unit(&snap, id);
                u.energy_milli == u.max_energy_milli
            });
        if all_full {
            full_energy_restored = true;
        }
        let living_tombs = snap
            .units
            .iter()
            .filter(|u| u.unit_id.starts_with("enemy.death:summon:") && u.hp > 0)
            .count();
        if living_tombs >= 2 {
            two_tombs_summoned = true;
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.death"))
            .unwrap_or(&legal[0])
            .clone();
        battle.apply(&cmd).unwrap();
    }

    assert!(
        full_energy_restored,
        "Phase 2 步入良夜 must restore full energy to all living allies"
    );
    assert!(
        two_tombs_summoned,
        "Phase 2 如水逝于水中 must capture 2 allies and summon 2 永眠墓碣"
    );
}

#[test]
fn death_meme_all_allies_in_morbid_dream_triggers_defeat() {
    let plan = PreparedBattle::official_encounter(
        &[pela("ally.solo", 100_000_000, 90_000, 100)],
        &[vec![enemy("enemy.death", "3014020", 80)]],
        7,
        3,
    )
    .expect("3014020 solo encounter");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic)
            .unwrap_or(&legal[0])
            .clone();
        battle.apply(&cmd).unwrap();
    }

    assert_eq!(
        battle.outcome(),
        Outcome::Defeat,
        "capturing the last remaining ally in 梦死 must immediately end battle in Defeat"
    );
}

fn sam_pick_combustion_cmd(battle: &Battle, checked_heal_reduction: bool) -> Command {
    let legal = battle.legal_actions();
    let turn_actor = battle
        .snapshot()
        .ordinary_actor_id
        .unwrap_or_else(|| legal[0].actor_id.clone());

    if !checked_heal_reduction && turn_actor == "ally.natasha" {
        legal
            .iter()
            .find(|c| {
                c.actor_id == "ally.natasha"
                    && c.action == Action::Skill
                    && c.target_id.as_deref() != Some("ally.natasha")
            })
            .cloned()
            .unwrap_or_else(|| legal[0].clone())
    } else if turn_actor == "ally.arlan" {
        // Arlan's Skill costs HP instead of SP; use Basic to generate SP for Pela & Hook.
        legal
            .iter()
            .find(|c| c.actor_id == "ally.arlan" && c.action == Action::Basic)
            .cloned()
            .unwrap_or_else(|| legal[0].clone())
    } else {
        legal
            .iter()
            .find(|c| {
                c.actor_id == turn_actor
                    && c.action == Action::Skill
                    && c.target_id.as_deref() == Some("enemy.sam")
            })
            .or_else(|| {
                legal
                    .iter()
                    .find(|c| c.actor_id == turn_actor && c.action == Action::Basic)
            })
            .cloned()
            .unwrap_or_else(|| legal[0].clone())
    }
}

fn sam_verify_secondary_combustion(battle: &mut Battle) {
    let mut saw_burning_sp_hp_loss = false;
    let mut saw_burning_sp_additional_dmg = false;
    let mut checked_heal_reduction = false;
    let mut exited_combustion = false;
    let mut sp_after_exit = 0_u8;
    let mut toughness_before_exit = unit(&battle.snapshot(), "enemy.sam").toughness;

    for _ in 0..40 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let events_before = battle.events().len();
        let cmd = sam_pick_combustion_cmd(battle, checked_heal_reduction);

        let is_natasha_other_heal = cmd.actor_id == "ally.natasha"
            && cmd.action == Action::Skill
            && cmd.target_id.as_deref() != Some("ally.natasha");
        let natasha_target = cmd.target_id.clone();
        let target_hp_before = natasha_target
            .as_deref()
            .map(|id| unit(&battle.snapshot(), id).hp);

        toughness_before_exit = unit(&battle.snapshot(), "enemy.sam").toughness;
        battle.apply(&cmd).unwrap();

        if is_natasha_other_heal {
            checked_heal_reduction = true;
            if let (Some(id), Some(hp_before)) = (natasha_target.as_deref(), target_hp_before) {
                let hp_after = unit(&battle.snapshot(), id).hp;
                let healed = hp_after.saturating_sub(hp_before);
                // Natasha has 60,000 HP -> normal skill heal = 10.5% * 60000 + 280 = 6580;
                // under Sam's -90% reduction it must be ~658 (well under 1500).
                assert!(
                    healed < 1_500,
                    "Sam 熔火垓心 must reduce non-self healing by 90% (healed={healed})"
                );
            }
        }

        for ev in &battle.events()[events_before..] {
            if ev.source_id.as_deref() == Some("enemy.sam")
                && matches!(ev.kind, EventKind::HpSpent { amount } if amount > 0)
                && ev.target_id.as_deref() != Some("enemy.sam")
            {
                saw_burning_sp_hp_loss = true;
            }
            if matches!(
                ev.kind,
                EventKind::Damage {
                    kind: DamageKind::Additional,
                    amount,
                    ..
                } if amount > 0
            ) && ev.target_id.as_deref() == Some("enemy.sam")
            {
                saw_burning_sp_additional_dmg = true;
            }
            if ev.target_id.as_deref() == Some("enemy.sam")
                && ev.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            {
                exited_combustion = true;
                sp_after_exit = battle.snapshot().skill_points;
            }
        }
        if exited_combustion {
            break;
        }
    }

    assert!(
        saw_burning_sp_hp_loss,
        "spending burning SP during 次级燃烧 must deduct ally HP"
    );
    assert!(
        saw_burning_sp_additional_dmg,
        "SP-spending attack during 次级燃烧 must deal +30% extra Additional Fire damage"
    );
    assert!(
        exited_combustion,
        "depleting 5 Molten Energy with SP-spending attacks must exit 次级燃烧"
    );
    assert_eq!(
        sp_after_exit,
        battle.snapshot().skill_point_cap,
        "exiting 次级燃烧 must restore all ally Skill Points to cap"
    );
    assert!(
        unit(&battle.snapshot(), "enemy.sam").toughness < toughness_before_exit,
        "depleting Molten Energy must deal 60 toughness reduction to Sam"
    );
    assert!(
        battle.events().iter().any(|e| {
            e.target_id.as_deref() == Some("enemy.sam")
                && e.kind == EventKind::StatusApplied(StatusKind::Vulnerability)
        }),
        "exiting 次级燃烧 must apply +50% Vulnerability to Sam"
    );
}

#[test]
fn sam_starts_weakness_locked_and_secondary_combustion_burns_sp_reduces_heal_and_exits_at_5_sp() {
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.arlan", 160_000_000, 60_000, 500),
            pela("ally.pela", 110_000_000, 60_000, 500),
            natasha("ally.natasha", 108_000_000, 60_000, 500),
            hook("ally.hook", 106_000_000, 60_000, 500),
        ],
        &[vec![enemy("enemy.sam", "3024020", 80)]],
        7,
        5,
    )
    .expect("3024020 encounter");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    let initial_toughness = unit(&battle.snapshot(), "enemy.sam").toughness;
    assert_eq!(initial_toughness, 200);

    // Arlan (Thunder, matches Sam weakness) attacks BEFORE Secondary Combustion:
    // Sam's 弱点无效 must keep toughness untouched at 200.
    let first_basic = battle
        .legal_actions()
        .into_iter()
        .find(|c| c.actor_id == "ally.arlan" && c.action == Action::Basic)
        .expect("arlan basic");
    battle.apply(&first_basic).unwrap();
    assert_eq!(
        unit(&battle.snapshot(), "enemy.sam").toughness,
        initial_toughness,
        "Sam must have 弱点无效 (toughness locked) before entering 次级燃烧"
    );

    // Step with Basics until Sam enters 次级燃烧.
    let mut entered_combustion = false;
    for _ in 0..20 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let entered_now = battle.events().iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.sam")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        });
        if entered_now {
            entered_combustion = true;
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic)
            .unwrap_or(&legal[0])
            .clone();
        battle.apply(&cmd).unwrap();
    }
    assert!(entered_combustion, "Sam must enter 次级燃烧 on Turn 2");

    sam_verify_secondary_combustion(&mut battle);
}

#[test]
fn sam_is_single_phase_boss_and_victory_triggers_at_zero_hp() {
    let plan = PreparedBattle::official_encounter(
        &[arlan_nuker("ally.arlan", 180_000_000)],
        &[vec![enemy("enemy.sam", "3024020", 80)]],
        7,
        3,
    )
    .expect("3024020 single-phase encounter");

    let mut battle = Battle::start(&plan, LogMode::Detailed);
    for _ in 0..25 {
        if battle.outcome() != Outcome::Ongoing {
            break;
        }
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Skill)
            .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
            .unwrap_or(&legal[0])
            .clone();
        battle.apply(&cmd).unwrap();
    }

    assert_eq!(
        battle.outcome(),
        Outcome::Victory,
        "3024020 Sam is a 1-phase Boss and must end in Victory when HP reaches 0"
    );
}

#[test]
fn batch22_bosses_are_deterministic() {
    for enemy_id in ["3014020", "3024020"] {
        let run = || {
            let plan = PreparedBattle::official_encounter(
                &[
                    hook("ally.hook", 130_000_000, 80_000, 1_500),
                    pela("ally.pela", 125_000_000, 80_000, 1_000),
                    natasha("ally.natasha", 120_000_000, 80_000, 1_000),
                ],
                &[vec![enemy("enemy.boss", enemy_id, 80)]],
                7,
                3,
            )
            .unwrap();
            let mut battle = Battle::start(&plan, LogMode::Detailed);
            for _ in 0..18 {
                if battle.outcome() != Outcome::Ongoing {
                    break;
                }
                let legal = battle.legal_actions();
                let cmd = legal
                    .iter()
                    .find(|c| c.action == Action::Skill)
                    .or_else(|| legal.iter().find(|c| c.action == Action::Basic))
                    .cloned()
                    .unwrap_or_else(|| legal[0].clone());
                battle.apply(&cmd).unwrap();
            }
            (battle.snapshot(), battle.events().to_vec())
        };

        let (snap_a, events_a) = run();
        let (snap_b, events_b) = run();
        assert_eq!(snap_a, snap_b, "{enemy_id} snapshot must be deterministic");
        assert_eq!(
            events_a, events_b,
            "{enemy_id} events must be deterministic"
        );
    }
}
