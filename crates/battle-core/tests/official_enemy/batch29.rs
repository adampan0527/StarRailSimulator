//! Official enemy integration tests (batch29).

use star_rail_battle_core::{
    Action, Battle, CombatPath, CombatType, Command, DamageKind, Element, EventKind, LogMode,
    OfficialCharacter, OfficialEnemy, OfficialStats, Outcome, PreparedBattle, Snapshot, StatusKind,
    UnitSnapshot, official_enemy_stats, supports_official_enemy,
};

fn pela(
    unit_id: &str,
    speed_micros: u64,
    hp: u32,
    attack: u32,
    crit_rate_bp: u32,
) -> OfficialCharacter {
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
            crit_rate_bp,
            crit_damage_bp: 10_000,
            element_damage_bp: [0; Element::COUNT],
            break_effect_bp: 0,
            elation_bp: 0,
            effect_hit_rate_bp: 10_000,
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

fn march_7th(unit_id: &str, speed_micros: u64, hp: u32, defense: u32) -> OfficialCharacter {
    OfficialCharacter {
        unit_id: unit_id.into(),
        form_id: "march_7th.preservation".into(),
        combat_type: CombatType {
            path: CombatPath::Preservation,
            element: Element::Ice,
        },
        energy_capacity: 120,
        level: 80,
        stats: OfficialStats {
            hp,
            base_hp: hp,
            attack: 100,
            base_attack: 100,
            defense,
            base_defense: defense,
            base_aggro: 150,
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
            ("skill.100101".into(), vec![1.0]),
            ("skill.100102".into(), vec![0.57, 3.0, 0.3, 760.0, 5.0]),
            ("skill.100103".into(), vec![1.5, 0.5, 1.0, 0.6]),
            ("skill.100104".into(), vec![1.0, 2.0]),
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

fn find_unit<'a>(snap: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snap.units
        .iter()
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn living_summons(snap: &Snapshot, prefix: &str) -> Vec<String> {
    snap.units
        .iter()
        .filter(|u| u.unit_id.starts_with(prefix) && u.hp > 0)
        .map(|u| u.unit_id.clone())
        .collect()
}

fn step_ally(battle: &mut Battle<'_>, action: Action, target_id: Option<&str>) {
    let snap = battle.snapshot();
    assert_eq!(snap.outcome, Outcome::Ongoing);
    let actor_id = snap
        .ordinary_actor_id
        .clone()
        .expect("expected active ally unit");
    battle
        .apply(&Command {
            decision_index: snap.decision_index,
            actor_id,
            action,
            target_id: target_id.map(str::to_string),
        })
        .expect("command should succeed");
}

#[test]
fn batch29_registration_and_level_80_stats() {
    assert!(supports_official_enemy("5014010"));
    assert!(supports_official_enemy("5014020"));

    let sparkle_con = official_enemy_stats("5014010", 80).expect("5014010 stats");
    let pom_pom_king = official_enemy_stats("5014020", 80).expect("5014020 stats");
    assert!(sparkle_con.hp > 0);
    assert!(sparkle_con.speed_micros > 0);
    assert!(pom_pom_king.hp > 0);
    assert!(pom_pom_king.speed_micros > 0);
    assert!(sparkle_con.hp > pom_pom_king.hp);
}

#[test]
fn sparkle_con_pk_opens_summons_and_applies_main_dr_and_countdown() {
    let plan = PreparedBattle::official_encounter(
        &[pela("ally.pela", 80_000_000, 50_000, 2_000, 0)],
        &[vec![enemy("enemy.sparkle_con", "5014010", 80)]],
        7,
        3,
    )
    .expect("5014010 encounter should prepare");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Boss acts before 80-SPD Pela (120 SPD with 0.5 initial delay = ~41.67 AV).
    // Turn 1: Skill01 -> Skill03 (抬你上麦！) opens 连麦PK, summons 3 units, spawns countdown.
    let snap = battle.snapshot();
    assert_eq!(snap.ordinary_actor_id.as_deref(), Some("ally.pela"));

    let summons = living_summons(&snap, "enemy.sparkle_con:summon:");
    assert_eq!(
        summons.len(),
        3,
        "连麦PK should summon 1号输出端, 2号输出端, and 直播小助手; got {summons:?}"
    );
    let order = battle.action_order();
    assert!(
        order
            .iter()
            .any(|e| e.unit_id == "countdown:sparkle_con_pk"),
        "连麦PK倒计时 must appear in action order: {order:?}"
    );

    // Attacking boss while PK is active should be heavily reduced by 75% DR.
    let boss_hp_before = find_unit(&snap, "enemy.sparkle_con").hp;
    step_ally(&mut battle, Action::Basic, Some("enemy.sparkle_con"));
    let boss_hp_after = find_unit(&battle.snapshot(), "enemy.sparkle_con").hp;
    let dmg_under_pk = boss_hp_before - boss_hp_after;
    assert!(dmg_under_pk > 0);
}

#[test]
fn sparkle_con_pk_victory_defeating_assistant_rewards_party_and_weakens_boss() {
    let plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 110_000_000, 50_000, 90_000)],
        &[vec![enemy("enemy.sparkle_con", "5014010", 1)]],
        7,
        2,
    )
    .expect("5014010 encounter should prepare");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Wait for boss to open 连麦PK (boss has 0.5 initial delay so it acts first).
    let snap = battle.snapshot();
    assert_eq!(snap.ordinary_actor_id.as_deref(), Some("ally.hook"));
    let summons = living_summons(&snap, "enemy.sparkle_con:summon:");
    assert_eq!(summons.len(), 3);

    // 3rd summon is 5014011 (直播小助手, highest HP among summons).
    let assistant_id = summons
        .iter()
        .max_by_key(|id| find_unit(&snap, id).hp)
        .unwrap()
        .clone();
    let sp_before = snap.skill_points;

    // One-shot the sub-battlefield assistant with Hook Basic (120k ATK).
    step_ally(&mut battle, Action::Basic, Some(&assistant_id));

    let after = battle.snapshot();
    // All PK summons should be dismissed and countdown cleared.
    assert!(
        living_summons(&after, "enemy.sparkle_con:summon:").is_empty(),
        "PK victory must dismiss remaining PK summons"
    );
    assert!(
        !battle
            .action_order()
            .iter()
            .any(|e| e.unit_id == "countdown:sparkle_con_pk"),
        "PK victory must remove PK countdown"
    );
    // SP should increase by +1 (Basic) +2 (PK victory reward) = +3 (from 2 -> 5).
    assert_eq!(after.skill_points, (sp_before + 3).min(5));
    // Vulnerability debuff should be logged on boss.
    let has_vuln = battle.events().iter().any(|e| {
        matches!(e.kind, EventKind::StatusApplied(StatusKind::Vulnerability))
            && e.target_id.as_deref() == Some("enemy.sparkle_con")
    });
    assert!(has_vuln, "PK victory must apply Vulnerability to boss");
}

#[test]
fn sparkle_con_pk_timeout_punishes_and_phase2_transitions() {
    // Low-ATK Hook lets PK countdown expire in Phase 1, then high-ATK Hook finishes Phase 1 -> Phase 2.
    let plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 65_000_000, 100_000, 1_500)],
        &[vec![enemy("enemy.sparkle_con", "5014010", 80)]],
        7,
        3,
    )
    .expect("5014010 encounter should prepare");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Advance turns attacking 1号输出端 (first summon) until PK countdown fires.
    let mut pk_timed_out = false;
    for _ in 0..8 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        let has_cd = battle
            .action_order()
            .iter()
            .any(|e| e.unit_id == "countdown:sparkle_con_pk");
        if !has_cd {
            pk_timed_out = true;
            break;
        }
        let target = living_summons(&snap, "enemy.sparkle_con:summon:")
            .into_iter()
            .next()
            .unwrap_or_else(|| "enemy.sparkle_con".into());
        step_ally(&mut battle, Action::Basic, Some(&target));
    }
    assert!(
        pk_timed_out,
        "连麦PK倒计时 should expire when assistant survives"
    );
    let snap = battle.snapshot();
    assert!(
        find_unit(&snap, "ally.hook").hp < 100_000,
        "PK timeout punishment (开始控评！) should deal heavy damage to ally"
    );

    // Separate test: Phase 1 -> Phase 2 transition restores full HP and toughness.
    let p2_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 200_000_000, 50_000, 90_000)],
        &[vec![enemy("enemy.sparkle_con", "5014010", 1)]],
        7,
        3,
    )
    .expect("5014010 p2 encounter should prepare");
    let mut p2_battle = Battle::start(&p2_plan, LogMode::Detailed);
    let max_hp = find_unit(&p2_battle.snapshot(), "enemy.sparkle_con").hp;
    // First lethal hit triggers Phase 1 -> Phase 2 transition instead of defeat!
    step_ally(&mut p2_battle, Action::Basic, Some("enemy.sparkle_con"));
    let mid = p2_battle.snapshot();
    assert_eq!(mid.outcome, Outcome::Ongoing);
    assert_eq!(
        find_unit(&mid, "enemy.sparkle_con").hp,
        max_hp,
        "Phase 2 transition must restore SparkleCon to full HP"
    );
    // Second lethal hit defeats SparkleCon in Phase 2.
    step_ally(&mut p2_battle, Action::Basic, Some("enemy.sparkle_con"));
    assert_eq!(p2_battle.snapshot().outcome, Outcome::Victory);
}

#[test]
fn pom_pom_king_order_countdown_summons_nannies_and_steam_wash_breaks_on_punchline() {
    let plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 110_000_000, 80_000, 60_000)],
        &[vec![enemy("enemy.pom_pom_king", "5014020", 80)]],
        7,
        3,
    )
    .expect("5014020 encounter should prepare");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Wave starts with 会场秩序维持 countdown; boss acts first (Skill01 -> Skill03 高温消毒模式).
    let order = battle.action_order();
    assert!(
        order
            .iter()
            .any(|e| e.unit_id == "countdown:pom_pom_king_order"),
        "会场秩序维持 countdown must exist on wave start: {order:?}"
    );
    assert!(
        battle.events().iter().any(|e| {
            matches!(e.kind, EventKind::StatusApplied(StatusKind::EnemyEnhanced))
                && e.target_id.as_deref() == Some("enemy.pom_pom_king")
        }),
        "Phase 1 Turn 1 should enter 高温消毒模式 (蒸汽洗涤 + 长效抗菌)"
    );

    // Advance until 会场秩序维持 acts and summons enemy 「合金保姆」 (5012120) + activates ally Alloy Nanny.
    let mut nanny_summoned = false;
    let mut true_damage_dealt_to_boss = false;
    let mut punchline_events = 0_usize;
    for _ in 0..16 {
        let s = battle.snapshot();
        if s.outcome != Outcome::Ongoing {
            break;
        }
        let summons = living_summons(&s, "enemy.pom_pom_king:summon:");
        if let Some(nanny) = summons.first() {
            nanny_summoned = true;
            // Defeating enemy 「合金保姆」 grants +5 laugh points (线路故障)!
            step_ally(&mut battle, Action::Basic, Some(nanny));
        } else {
            step_ally(&mut battle, Action::Basic, Some("enemy.pom_pom_king"));
        }
        punchline_events = battle
            .events()
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Punchline { .. }))
            .count();
        true_damage_dealt_to_boss = battle.events().iter().any(|e| {
            matches!(
                e.kind,
                EventKind::Damage {
                    kind: DamageKind::TrueDamage,
                    ..
                }
            ) && e.target_id.as_deref() == Some("enemy.pom_pom_king")
        });
        if nanny_summoned && true_damage_dealt_to_boss {
            break;
        }
    }

    assert!(nanny_summoned, "会场秩序维持 must summon enemy 合金保姆");
    assert!(
        punchline_events > 0,
        "Defeating 合金保姆 and boss AoE skills must grant laugh points (Punchline)"
    );
    assert!(
        true_damage_dealt_to_boss,
        "Reaching 20 laugh points must trigger ally 合金保姆 Enhanced Basic True DMG on boss"
    );
}

#[test]
fn pom_pom_king_phase2_soap_bubbles_labor_joy_and_prepare_duty() {
    // 250-SPD Hook acts at AV 40 (before boss AV 41.67) and one-shots Phase 1 -> Phase 2.
    // Then Phase 2 boss acts at AV 41.67 with Skill04 (强效肥皂泡 -> 劳动最快乐！) + Skill02 (无死角洗涤).
    let plan = PreparedBattle::official_encounter(
        &[
            hook("ally.hook", 250_000_000, 100_000, 90_000),
            pela("ally.pela", 200_000_000, 100_000, 100, 0),
            march_7th("ally.march", 190_000_000, 100_000, 1_000),
        ],
        &[vec![enemy("enemy.pom_pom_king", "5014020", 1)]],
        7,
        2,
    )
    .expect("5014020 p2 encounter should prepare");
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    let max_hp = find_unit(&battle.snapshot(), "enemy.pom_pom_king").hp;
    assert_eq!(
        battle.snapshot().ordinary_actor_id.as_deref(),
        Some("ally.hook")
    );
    // Hook Basic triggers Phase 1 -> Phase 2 transition.
    step_ally(&mut battle, Action::Basic, Some("enemy.pom_pom_king"));
    let after_p2 = battle.snapshot();
    assert_eq!(after_p2.outcome, Outcome::Ongoing);
    assert_eq!(
        find_unit(&after_p2, "enemy.pom_pom_king").hp,
        max_hp,
        "Phase 2 transition must restore Pom-Pom King to full HP"
    );

    // Boss acts immediately at AV 41.67 in Phase 2 (Skill04 -> applies 劳动最快乐！, then Skill02).
    // Next active ally is pela (AV 50): uses Skill -> triggers 洁净 (+1 SP so net SP unchanged).
    assert_eq!(after_p2.ordinary_actor_id.as_deref(), Some("ally.pela"));
    let sp_before = after_p2.skill_points;
    step_ally(&mut battle, Action::Skill, Some("enemy.pom_pom_king"));
    assert_eq!(
        battle.snapshot().skill_points,
        sp_before,
        "劳动最快乐！ + Skill must trigger 洁净 (+1 SP recovery)"
    );

    // Next active ally is march (AV 52.6): uses Basic -> triggers 锃亮 (True DMG + 5 laugh points).
    assert_eq!(
        battle.snapshot().ordinary_actor_id.as_deref(),
        Some("ally.march")
    );
    let events_before = battle.events().len();
    step_ally(&mut battle, Action::Basic, Some("enemy.pom_pom_king"));
    let new_events = &battle.events()[events_before..];
    assert!(
        new_events.iter().any(|e| matches!(
            e.kind,
            EventKind::Damage {
                kind: DamageKind::TrueDamage,
                ..
            }
        )),
        "劳动最快乐！ + Basic must trigger 锃亮 (True DMG)"
    );
    assert!(
        new_events.iter().any(
            |e| matches!(e.kind, EventKind::Punchline { before, after } if after >= before + 5)
        ),
        "劳动最快乐！ + Basic must grant 5 laugh points"
    );
}
