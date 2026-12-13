//! Official enemy integration tests (batch30).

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
            attack: 1_200,
            base_attack: 1_200,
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
            effect_hit_rate_bp: 10_000,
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

fn unit<'a>(snapshot: &'a Snapshot, id: &str) -> &'a UnitSnapshot {
    snapshot
        .units
        .iter()
        .find(|u| u.unit_id == id)
        .unwrap_or_else(|| panic!("missing unit {id}"))
}

fn first_living_summon_id(snapshot: &Snapshot, prefix: &str) -> Option<String> {
    snapshot
        .units
        .iter()
        .find(|u| u.unit_id.starts_with(prefix) && u.hp > 0)
        .map(|u| u.unit_id.clone())
}

fn pick_command(battle: &Battle<'_>, preferred_action: Action, target_id: &str) -> Command {
    let actions = battle.legal_actions();
    actions
        .iter()
        .find(|cmd| cmd.action == preferred_action && cmd.target_id.as_deref() == Some(target_id))
        .or_else(|| {
            actions.iter().find(|cmd| {
                cmd.action == Action::Basic && cmd.target_id.as_deref() == Some(target_id)
            })
        })
        .or_else(|| actions.iter().find(|cmd| cmd.action == Action::Basic))
        .or_else(|| actions.first())
        .cloned()
        .expect("expected at least one legal action")
}

#[test]
fn batch30_verified_registration_and_stats() {
    assert!(supports_official_enemy("5014030"));
    assert!(supports_official_enemy("5024010"));

    let painter = official_enemy_stats("5014030", 80).expect("5014030 stats");
    assert!(painter.hp > 0);
    assert_eq!(painter.max_toughness, 360);
    assert!(painter.weaknesses[Element::Fire.index()]);
    assert!(painter.weaknesses[Element::Thunder.index()]);
    assert!(painter.weaknesses[Element::Quantum.index()]);

    let lotus = official_enemy_stats("5024010", 80).expect("5024010 stats");
    assert!(lotus.hp > 0);
    assert_eq!(lotus.max_toughness, 240);
    assert!(lotus.weaknesses[Element::Physical.index()]);
    assert!(lotus.weaknesses[Element::Thunder.index()]);
    assert!(lotus.weaknesses[Element::Imaginary.index()]);
}

#[test]
fn murata_painter_5014030_phase1_rotation_inferno_and_summon_enhance() {
    let team = vec![
        hook("ally.hook", 100_000_000, 100_000, 18_000),
        march_7th("ally.march", 95_000_000, 100_000, 2_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "enemy.painter".into(),
        enemy_id: "5014030".into(),
        level: 40,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 101, 3).expect("prepare");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let mut saw_inferno_applied = false;
    let mut saw_inferno_dot = false;
    let mut saw_summon_alive = false;
    let mut saw_summon_death_boss_fire_dmg = false;
    let mut saw_summon_death_sp_restore = false;

    for _ in 0..50 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        let actions = battle.legal_actions();
        let Some(first) = actions.first() else {
            break;
        };
        let actor_id = first.actor_id.clone();
        let events_before = battle.events().len();
        let boss_hp_before = unit(&snap, "enemy.painter").hp;
        let sp_before = snap.skill_points;

        if let Some(summon_id) = first_living_summon_id(&snap, "enemy.painter:summon:") {
            saw_summon_alive = true;
            let cmd = if actor_id == "ally.hook" {
                pick_command(&battle, Action::Skill, &summon_id)
            } else {
                pick_command(&battle, Action::Skill, &actor_id)
            };
            battle.apply(&cmd).expect("apply action");
            let after = battle.snapshot();
            if unit(&after, &summon_id).hp == 0 {
                if unit(&after, "enemy.painter").hp < boss_hp_before {
                    saw_summon_death_boss_fire_dmg = true;
                }
                if after.skill_points >= sp_before {
                    saw_summon_death_sp_restore = true;
                }
            }
        } else {
            let cmd = if actor_id == "ally.march" {
                pick_command(&battle, Action::Skill, &actor_id)
            } else {
                pick_command(&battle, Action::Basic, "enemy.painter")
            };
            battle.apply(&cmd).expect("apply action");
        }

        for event in &battle.events()[events_before..] {
            if matches!(
                event.kind,
                EventKind::StatusApplied(StatusKind::BalefireBind)
            ) {
                saw_inferno_applied = true;
            }
            if matches!(
                event.kind,
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    ..
                }
            ) && event
                .target_id
                .as_deref()
                .is_some_and(|t| t.starts_with("ally."))
            {
                saw_inferno_dot = true;
            }
        }
        if saw_inferno_applied
            && saw_inferno_dot
            && saw_summon_alive
            && saw_summon_death_boss_fire_dmg
            && saw_summon_death_sp_restore
        {
            break;
        }
    }

    assert!(saw_inferno_applied, "5014030 should apply 【怨火灼身】");
    assert!(
        saw_inferno_dot,
        "【怨火灼身】 should deal turn-start Fire DoT to afflicted ally"
    );
    assert!(saw_summon_alive, "5014030 Skill05 should summon 502302001");
    assert!(
        saw_summon_death_boss_fire_dmg,
        "defeating 【人外魔境】 summon should deal Fire damage to 5014030"
    );
    assert!(
        saw_summon_death_sp_restore,
        "defeating 【人外魔境】 summon should restore SP to the party"
    );
}

#[test]
fn murata_painter_5014030_phase2_transition_and_defeat() {
    let team = vec![
        hook("ally.hook", 150_000_000, 100_000, 8_000),
        pela("ally.pela", 140_000_000, 100_000, 8_000, 10_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "enemy.painter".into(),
        enemy_id: "5014030".into(),
        level: 40,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 202, 5).expect("prepare");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let max_hp = unit(&battle.snapshot(), "enemy.painter").max_hp;
    let mut saw_phase2_refill = false;
    let mut prev_hp = max_hp;

    for _ in 0..50 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        let preferred = if snap.skill_points > 0 {
            Action::Skill
        } else {
            Action::Basic
        };
        let cmd = pick_command(&battle, preferred, "enemy.painter");
        battle.apply(&cmd).expect("attack painter");
        let after = battle.snapshot();
        let cur_hp = unit(&after, "enemy.painter").hp;
        if cur_hp > prev_hp && cur_hp == max_hp {
            saw_phase2_refill = true;
        }
        prev_hp = cur_hp;
    }

    assert!(
        saw_phase2_refill,
        "5014030 must transition to Phase 2 and refill HP"
    );
    assert_eq!(
        battle.snapshot().outcome,
        Outcome::Victory,
        "defeating 5014030 in Phase 2 should win the battle"
    );
}

#[test]
fn evil_lotus_5024010_wave_init_bud_smile_punchline_and_laugh_stop() {
    let team = vec![
        welt("ally.welt", 120_000_000, 100_000, 18_000),
        pela("ally.pela", 115_000_000, 100_000, 18_000, 10_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "enemy.lotus".into(),
        enemy_id: "5024010".into(),
        level: 40,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 303, 5).expect("prepare");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    // Wave start spawns 2 buds; 5024010 (144 SPD, 0.5 initial delay) acts before allies and
    // applies 【幸福】, which spawns a 3rd bud on the first ally's turn start.
    let init_snap = battle.snapshot();
    let init_buds: Vec<_> = init_snap
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.lotus:summon:") && u.hp > 0)
        .collect();
    assert!(
        init_buds.len() >= 2,
        "5024010 should have at least 2 living 5022010 buds at start, got {}",
        init_buds.len()
    );

    let mut saw_smile_buff = false;
    let mut saw_bud_punchline = false;
    let mut saw_happiness_applied = false;
    let mut saw_laugh_stop_vuln = false;

    for _ in 0..80 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        let events_before = battle.events().len();
        let target = first_living_summon_id(&snap, "enemy.lotus:summon:")
            .unwrap_or_else(|| "enemy.lotus".into());
        let preferred = if snap.skill_points > 0 && target != "enemy.lotus" {
            Action::Skill
        } else {
            Action::Basic
        };
        let cmd = pick_command(&battle, preferred, &target);
        battle.apply(&cmd).expect("ally attacks bud or lotus");

        for event in &battle.events()[events_before..] {
            if matches!(
                event.kind,
                EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            ) && event.target_id.as_deref() == Some("enemy.lotus")
            {
                saw_smile_buff = true;
            }
            if matches!(event.kind, EventKind::Punchline { before, after } if after >= before + 5) {
                saw_bud_punchline = true;
            }
            if matches!(event.kind, EventKind::StatusApplied(StatusKind::TargetLock)) {
                saw_happiness_applied = true;
            }
            if matches!(
                event.kind,
                EventKind::StatusApplied(StatusKind::Vulnerability)
            ) && event.target_id.as_deref() == Some("enemy.lotus")
            {
                saw_laugh_stop_vuln = true;
            }
        }
        if saw_smile_buff && saw_bud_punchline && saw_happiness_applied && saw_laugh_stop_vuln {
            break;
        }
    }

    assert!(
        saw_smile_buff,
        "5022010 初绽 should grant 【邪笑】 to 5024010"
    );
    assert!(
        saw_bud_punchline,
        "defeating 5022010 should trigger 致死嘲弄 (+5 Punchlines)"
    );
    assert!(
        saw_happiness_applied,
        "5024010 Skill04 should apply 【幸福】 to allies"
    );
    assert!(
        saw_laugh_stop_vuln,
        "defeating 6 enemies should trigger 【笑止】 vulnerability on 5024010"
    );
}

#[test]
fn evil_lotus_5024010_happiness_puppet_drain_and_phase2_charge_lock() {
    let team = vec![
        march_7th("ally.march", 100_000_000, 100_000, 2_000),
        welt("ally.welt", 130_000_000, 100_000, 18_000),
    ];
    let waves = vec![vec![OfficialEnemy {
        unit_id: "enemy.lotus".into(),
        enemy_id: "5024010".into(),
        level: 40,
    }]];
    let prepared = PreparedBattle::official_encounter(&team, &waves, 404, 5).expect("prepare");
    let mut battle = Battle::start(&prepared, LogMode::Detailed);

    let max_hp = unit(&battle.snapshot(), "enemy.lotus").max_hp;
    let mut saw_drain_heal = false;
    let mut saw_puppet_or_control = false;
    let mut saw_phase2 = false;
    let mut saw_charge_toughness_lock = false;
    let mut total_dmg_to_lotus: u64 = 0;

    for _ in 0..80 {
        let snap = battle.snapshot();
        if snap.outcome != Outcome::Ongoing {
            break;
        }
        let actions = battle.legal_actions();
        let Some(first) = actions.first() else {
            break;
        };
        let actor_id = first.actor_id.clone();
        let events_before = battle.events().len();
        let lotus_before = unit(&snap, "enemy.lotus");
        let lotus_tough_before = lotus_before.toughness;

        let cmd = if actor_id == "ally.march" {
            // Non-attacking skill lets 【幸福】 accumulate toward 6 stacks -> 【幸福傀儡】.
            if snap.skill_points > 0 {
                pick_command(&battle, Action::Skill, "ally.march")
            } else {
                pick_command(&battle, Action::Basic, "enemy.lotus")
            }
        } else if !saw_phase2 && snap.skill_points > 0 {
            pick_command(&battle, Action::Skill, "enemy.lotus")
        } else {
            pick_command(&battle, Action::Basic, "enemy.lotus")
        };
        battle.apply(&cmd).expect("apply action");

        let after = battle.snapshot();
        let lotus_after = unit(&after, "enemy.lotus");

        for event in &battle.events()[events_before..] {
            if let EventKind::Damage { hp_loss, .. } = event.kind
                && event.target_id.as_deref() == Some("enemy.lotus")
            {
                total_dmg_to_lotus += u64::from(hp_loss);
            }
            if matches!(event.kind, EventKind::Heal { amount } if amount > 0)
                && event.target_id.as_deref() == Some("enemy.lotus")
            {
                saw_drain_heal = true;
            }
            if matches!(
                event.kind,
                EventKind::StatusApplied(StatusKind::Fear | StatusKind::Taunt)
            ) {
                saw_puppet_or_control = true;
            }
        }
        if total_dmg_to_lotus >= u64::from(max_hp) && lotus_after.hp > 0 {
            saw_phase2 = true;
        }

        // If Welt (Imaginary = weakness) attacked 5024010 in Phase 2 while toughness was > 0
        // and toughness did not decrease, Weakness Lock (待放) was active.
        if saw_phase2
            && actor_id == "ally.welt"
            && lotus_tough_before > 0
            && lotus_after.hp > 0
            && lotus_after.toughness == lotus_tough_before
        {
            saw_charge_toughness_lock = true;
        }

        if saw_drain_heal && saw_puppet_or_control && saw_phase2 && saw_charge_toughness_lock {
            break;
        }
    }

    assert!(
        saw_drain_heal,
        "5024010 Skill03 凶梦汲取 should heal 5024010 from afflicted allies"
    );
    assert!(
        saw_puppet_or_control,
        "5024010 should convert 【幸福】>=6 into 【幸福傀儡】 / control"
    );
    assert!(saw_phase2, "5024010 must transition to Phase 2");
    assert!(
        saw_charge_toughness_lock,
        "5024010 Phase 2 Skill05 待放 should lock toughness against weakness attacks"
    );
}
