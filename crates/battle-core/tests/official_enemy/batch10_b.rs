//! Official enemy integration tests (batch10_b).

use super::batch10_a::*;
use star_rail_battle_core::{
    Action, Battle, Command, DamageKind, EventKind, LogMode, PreparedBattle, StatusKind,
};

#[test]
fn ipc_grunts_gain_consume_and_transfer_performance_points_on_break_and_defeat() {
    ipc_grunts_part1_alternating_pp();
    let base_hook_skill_dmg = ipc_grunts_measure_hook_baseline();
    ipc_grunts_part2_break_transfer(base_hook_skill_dmg);
    ipc_grunts_part3_simultaneous_break_and_kill();
}

fn ipc_grunts_part1_alternating_pp() {
    // Part 1: 8032010 Field Personnel (Single 280% Phys) & 8032020 Security Personnel (Blast 200%/160% Phys)
    // alternate unboosted attack (+1 PP) -> boosted +50% attack (consumes PP) -> unboosted attack!
    let grunt_plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.left", 40_000_000, 90_000, 50),
            natasha("ally.mid", 39_000_000, 90_000, false),
            pela("ally.right", 38_000_000, 90_000, 50),
        ],
        &[vec![enemy("enemy.field", "8032010", 80)]],
        1,
        3,
    )
    .unwrap();
    let mut grunt_battle = Battle::start(&grunt_plan, LogMode::Detailed);
    // Run until Field Personnel has attacked 3 times.
    let mut hits: Vec<u32> = Vec::new();
    for _ in 0..8 {
        hits = grunt_battle
            .events()
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } if e.source_id.as_deref() == Some("enemy.field") => Some(amount),
                _ => None,
            })
            .collect();
        if hits.len() >= 3 {
            break;
        }
        let legal = grunt_battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic)
            .cloned()
            .unwrap();
        grunt_battle.apply(&cmd).unwrap();
    }
    assert!(hits.len() >= 3, "expected 3 Field Personnel attacks");
    // Turn 1: unboosted; Turn 2: +50% DMG; Turn 3: unboosted again!
    assert_eq!(hits[0], hits[2], "Turn 3 must return to unboosted damage");
    assert!(
        hits[1] * 100 >= hits[0] * 145 && hits[1] * 100 <= hits[0] * 155,
        "Turn 2 with 1 Performance Point must deal ~1.5x Turn 1 damage: {hits:?}"
    );
}

fn ipc_grunts_measure_hook_baseline() -> u32 {
    // Part 2: Security Personnel (8032020) Blast hits main (200%) + adjacent (160%) and transfers 1 PP on Break
    // to Hook (Fire, 20 toughness Skill vs 30 max toughness -> Basic 10 + Skill 20 breaks!).
    // Compare Hook's Skill damage on a target dummy enemy WITHOUT PP vs WITH 1 stolen PP (+50% DMG)!
    let baseline_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 150_000_000, 80_000, 2_000)],
        &[vec![enemy("enemy.target", "8001010", 80)]],
        9,
        5,
    )
    .unwrap();
    let mut baseline = Battle::start(&baseline_plan, LogMode::Detailed);
    let base_skill_cmd = baseline
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill)
        .unwrap();
    baseline.apply(&base_skill_cmd).unwrap();
    baseline
        .events()
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("ally.hook") => Some(amount),
            _ => None,
        })
        .expect("baseline Hook skill dmg")
}

fn ipc_grunts_part2_break_transfer(base_hook_skill_dmg: u32) {
    // Now pair Security Personnel (8032020, Fire weak, 30 toughness) + Flamespawn (8001010).
    // Let Security attack first (Hook slower at 90 SPD) so Security gains 1 Performance Point!
    let transfer_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 90_000_000, 80_000, 2_000)],
        &[vec![
            enemy("enemy.sec", "8032020", 80),
            enemy("enemy.target", "8001010", 80),
        ]],
        9,
        5,
    )
    .unwrap();
    let mut transfer = Battle::start(&transfer_plan, LogMode::Detailed);
    // Security already acted Turn 1 and gained 1 Performance Point.
    assert!(transfer.events().iter().any(|e| {
        e.source_id.as_deref() == Some("enemy.sec")
            && e.target_id.as_deref() == Some("enemy.sec")
            && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
    }));

    // Hook Basic on Security (10 toughness, remaining 20) -> then Hook Skill on Security (20 toughness -> BREAKS!).
    let cmd1 = transfer
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.sec"))
        .unwrap();
    transfer.apply(&cmd1).unwrap();
    // Wait for Hook's next turn and Break Security! (Wait: Security may act Turn 2 and consume PP if Hook is too slow;
    // instead, break Security on Turn 1 using Hook Skill (20) after Herta/Hook? Wait: let's check if Security acted again!)
    let sec_has_pp = {
        let gained = transfer
            .events()
            .iter()
            .filter(|e| {
                e.target_id.as_deref() == Some("enemy.sec")
                    && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            })
            .count();
        let lost = transfer
            .events()
            .iter()
            .filter(|e| {
                e.target_id.as_deref() == Some("enemy.sec")
                    && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
            })
            .count();
        gained > lost
    };
    if !sec_has_pp {
        // Security took Turn 2 (consumed PP) -> let Security attack once more (Turn 3) to regain PP, then Hook Skill breaks!
        let cmd_wait = transfer
            .legal_actions()
            .into_iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.target"))
            .unwrap();
        transfer.apply(&cmd_wait).unwrap();
    }
    // Now Hook uses Skill on Security (20 toughness -> breaks Security while it holds 1 PP!).
    let prev_break = transfer.events().len();
    let cmd_break = transfer
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.sec"))
        .unwrap();
    transfer.apply(&cmd_break).unwrap();
    assert!(
        transfer.events()[prev_break..].iter().any(|e| {
            e.source_id.as_deref() == Some("enemy.sec")
                && e.target_id.as_deref() == Some("ally.hook")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        }),
        "Breaking IPC Grunt with Performance Point must transfer it to Hook"
    );

    ipc_grunts_assert_boosted_skill(&mut transfer, base_hook_skill_dmg);
}

fn ipc_grunts_assert_boosted_skill(transfer: &mut Battle, base_hook_skill_dmg: u32) {
    // Hook's NEXT Skill on Flamespawn must deal ~1.5x base damage (+50% DMG dealt) and consume the PP!
    let prev_boosted = transfer.events().len();
    let cmd_boosted = transfer
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.target"))
        .unwrap();
    transfer.apply(&cmd_boosted).unwrap();
    let boosted_hook_skill_dmg = transfer.events()[prev_boosted..]
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("ally.hook")
                && e.target_id.as_deref() == Some("enemy.target") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .expect("boosted Hook skill dmg");
    assert!(
        boosted_hook_skill_dmg * 100 >= base_hook_skill_dmg * 145
            && boosted_hook_skill_dmg * 100 <= base_hook_skill_dmg * 155,
        "1 stolen Performance Point must boost ally DMG by +50%: base={base_hook_skill_dmg}, boosted={boosted_hook_skill_dmg}"
    );
    assert!(
        transfer.events()[prev_boosted..].iter().any(|e| {
            e.target_id.as_deref() == Some("ally.hook")
                && e.kind == EventKind::StatusExpired(StatusKind::EnemyEnhanced)
        }),
        "Performance Point buff must be consumed after the ally's boosted attack"
    );
}

fn ipc_grunts_part3_simultaneous_break_and_kill() {
    // Part 3: Defeating an IPC Grunt holding 1 PP (even if the same hit simultaneously breaks & kills it!)
    // must transfer exactly 1 PP (+50% DMG, never double-counted via AlreadyAdd guard).
    let kill_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 90_000_000, 80_000, 80_000)],
        &[vec![
            enemy("enemy.field", "8032010", 80),
            enemy("enemy.target", "8001010", 80),
        ]],
        9,
        5,
    )
    .unwrap();
    let mut kill_battle = Battle::start(&kill_plan, LogMode::Detailed);
    // Field Personnel (8032010, Fire weak, 20 toughness) already attacked Turn 1 and gained 1 PP.
    // Hook's massive ATK Skill both breaks (20 >= 20) AND defeats Field Personnel in one strike!
    let prev_kill = kill_battle.events().len();
    let cmd_kill = kill_battle
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill && c.target_id.as_deref() == Some("enemy.field"))
        .unwrap();
    kill_battle.apply(&cmd_kill).unwrap();
    let pp_grants_on_kill = kill_battle.events()[prev_kill..]
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.field")
                && e.target_id.as_deref() == Some("ally.hook")
                && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
        })
        .count();
    assert_eq!(
        pp_grants_on_kill, 1,
        "Simultaneous break + defeat must transfer Performance Point exactly once"
    );
}

#[test]
fn senior_staff_team_leader_summons_absorbs_performance_points_and_transfers_3_stacks_on_break() {
    team_leader_part1_full_cycle();
    team_leader_part2_break_steal_3_pp();
}

fn team_leader_part1_full_cycle() {
    // Part 1: Verify Team Leader (8033010) full 3-turn cycle:
    // Turn 1: Skill01 (处分 320% Phys Single -> gains 1 PP) + Skill05 (团建: summons 3 grunts + grants 1 PP to each grunt).
    // Turn 2: Skill04 (720度考核: absorbs PP from all grunts -> reaches max 3 PP = +150% DMG!) + Skill02 (培训中… Charge).
    // Turn 3: Skill03 (企业文化冲击: 8-hit 360% Phys AoE with +150% DMG -> consumes all 3 PP!) + Skill05/Skill06.
    let plan = PreparedBattle::official_encounter(
        &[
            arlan("ally.a", 50_000_000, 90_000, 50),
            natasha("ally.b", 49_000_000, 90_000, false),
        ],
        &[vec![enemy("enemy.boss", "8033010", 80)]],
        11,
        5,
    )
    .unwrap();
    let mut battle = Battle::start(&plan, LogMode::Detailed);

    // Turn 1 already happened (Team Leader has 120 base SPD -> ~144 SPD at Lv80 vs 50 SPD allies):
    // Verify 3 grunts were summoned and received Performance Points.
    let snap_t1 = battle.snapshot();
    let summoned_grunts: Vec<_> = snap_t1
        .units
        .iter()
        .filter(|u| u.unit_id.starts_with("enemy.boss:summon:") && u.hp > 0)
        .collect();
    assert_eq!(
        summoned_grunts.len(),
        3,
        "Team Leader Skill05 must summon 3 IPC grunts"
    );

    // Verify Skill01 Turn 1 damage (unboosted 320% Phys Single)
    let turn1_single_dmg = battle
        .events()
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("enemy.boss") => Some(amount),
            _ => None,
        })
        .expect("Team Leader Turn 1 Skill01 hit");

    // Advance until Team Leader finishes Turn 3 (Skill03 8-hit AoE).
    let mut boss_turns = battle
        .events()
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .count();
    for _ in 0..12 {
        if boss_turns >= 3 {
            break;
        }
        let prev = battle.events().len();
        let legal = battle.legal_actions();
        let cmd = legal
            .iter()
            .find(|c| c.action == Action::Basic && c.target_id.as_deref() == Some("enemy.boss"))
            .cloned()
            .unwrap_or_else(|| legal[0].clone());
        battle.apply(&cmd).unwrap();
        boss_turns += battle.events()[prev..]
            .iter()
            .filter(|e| {
                e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
            })
            .count();
    }
    assert!(boss_turns >= 3, "Team Leader must reach Turn 3");
    team_leader_assert_turn3_aoe(&battle, turn1_single_dmg);
}

fn team_leader_assert_turn3_aoe(battle: &Battle, turn1_single_dmg: u32) {
    // Find Turn 3 start index and verify 8 hits on ally.a from Skill03 (企业文化冲击)
    // boosted by 3 Performance Points (+150% DMG = 2.5x): 360% * 2.5 = 900% vs Turn 1 320% (~2.81x).
    let t3_start = battle
        .events()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .nth(2)
        .map(|(idx, _)| idx)
        .expect("Turn 3 start");
    let t3_hits_on_a: Vec<u32> = battle.events()[t3_start..]
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("enemy.boss")
                && e.target_id.as_deref() == Some("ally.a") =>
            {
                Some(amount)
            }
            _ => None,
        })
        .collect();
    // Turn 3 has Skill03 (8 AoE hits on ally.a) + possibly Skill06 (3 hits if field full)
    assert!(
        t3_hits_on_a.len() >= 8,
        "Team Leader Skill03 must hit each ally 8 times: got {}",
        t3_hits_on_a.len()
    );
    let skill03_total_on_a: u32 = t3_hits_on_a[..8].iter().sum();
    // 360% * 2.5 / 320% = 2.8125x
    assert!(
        u64::from(skill03_total_on_a) * 100 >= u64::from(turn1_single_dmg) * 265,
        "3-PP Skill03 ({skill03_total_on_a}) must be ~2.81x unboosted Skill01 ({turn1_single_dmg})"
    );
}

fn team_leader_measure_hook_baseline() -> u32 {
    // Part 2: Break Team Leader while it holds 3 Performance Points (right after Turn 2 Appraisal + Charge!)
    // and verify the breaking ally receives all 3 stacks (+150% DMG -> ~2.5x Skill damage)!
    // Use Flamespawn (8001010, 83 base SPD -> slower than Team Leader's 120 base SPD, and NOT Fire weak!)
    // as an untouched, unbroken target dummy so Team Leader acts FIRST with seed 11 (exact same RNG as Part 1!).
    let base_hook_plan = PreparedBattle::official_encounter(
        &[hook("ally.hook", 200_000_000, 80_000, 2_000)],
        &[vec![enemy("enemy.target", "8001010", 80)]],
        19,
        5,
    )
    .unwrap();
    let mut base_hook = Battle::start(&base_hook_plan, LogMode::Detailed);
    let base_cmd = base_hook
        .legal_actions()
        .into_iter()
        .find(|c| c.action == Action::Skill)
        .unwrap();
    base_hook.apply(&base_cmd).unwrap();
    base_hook
        .events()
        .iter()
        .find_map(|e| match e.kind {
            EventKind::Damage {
                kind: DamageKind::Direct,
                amount,
                ..
            } if e.source_id.as_deref() == Some("ally.hook") => Some(amount),
            _ => None,
        })
        .unwrap()
}

fn team_leader_choose_break_cmd(break_battle: &Battle, hook_stole_3_pp: bool) -> (String, Command) {
    let snap = break_battle.snapshot();
    let boss_tough = unit(&snap, "enemy.boss").toughness;
    let actor_id = break_battle.ordinary_actor().unwrap().to_owned();
    let legal = break_battle.legal_actions();

    let cmd = if actor_id == "ally.hook" {
        if hook_stole_3_pp {
            // Unleash Hook Skill on untouched, unbroken Direwolf dummy to measure 3-stack (+150% DMG) boost!
            legal
                .iter()
                .find(|c| {
                    c.actor_id == "ally.hook"
                        && c.action == Action::Skill
                        && c.target_id.as_deref() == Some("enemy.target")
                })
                .cloned()
                .unwrap()
        } else {
            // Round 1 chips Boss (80 -> 60); Round 2 breaks Boss (20 -> 0) right after Turn 2 Appraisal!
            legal
                .iter()
                .find(|c| {
                    c.actor_id == "ally.hook"
                        && c.action == Action::Skill
                        && c.target_id.as_deref() == Some("enemy.boss")
                })
                .cloned()
                .unwrap()
        }
    } else if actor_id == "ally.pela" && !hook_stole_3_pp && boss_tough > 20 {
        // Pela uses Skill on Boss (-20 toughness in Round 1 and Round 2).
        legal
            .iter()
            .find(|c| {
                c.actor_id == "ally.pela"
                    && c.action == Action::Skill
                    && c.target_id.as_deref() == Some("enemy.boss")
            })
            .cloned()
            .unwrap()
    } else {
        // March & Herta always use Basic on Boss (-10 each, +1 SP, never touching Direwolf dummy!).
        legal
            .iter()
            .find(|c| {
                c.actor_id == actor_id
                    && c.action == Action::Basic
                    && c.target_id.as_deref() == Some("enemy.boss")
            })
            .cloned()
            .unwrap_or_else(|| legal[0].clone())
    };
    (actor_id, cmd)
}

fn team_leader_part2_break_steal_3_pp() {
    let base_dmg = team_leader_measure_hook_baseline();

    // Pela (Ice, 143 SPD) + March 7th (Ice, 142 SPD) + Herta (Ice, 141 SPD) + Hook (Fire, 140 SPD)
    // vs Team Leader (Fire/Ice weak, 120 toughness) + Flamespawn dummy (83 base SPD -> acts AFTER Boss Turn 1!).
    // All other units act AFTER Team Leader's Turn 1 (69.4 AV), so seed 11 produces the exact same 2nd PRNG draw as Part 1
    // (summoning 2x 1.0-AV grunts that still hold 1 PP at Turn 2, giving Team Leader full 3 Performance Points!).
    // Round 1 (69.9-71.4 AV): Pela Skill (-20), March Basic (-10), Herta Basic (-10), Hook Skill (-20) -> 60 toughness.
    // Boss Turn 2 (138.9 AV): Skill04 Appraisal absorbs 2 PP -> 3 PP (+150% DMG) + Skill02 Charge!
    // Round 2 (139.9-142.9 AV): Pela Skill (-20), March Basic (-10), Herta Basic (-10) -> 20 toughness, then Hook Skill breaks Boss!
    // Round 3 (214.3 AV): Hook Skill on untouched, unbroken Flamespawn measures the exact +150% (2.5x) boost!
    let break_plan = PreparedBattle::official_encounter(
        &[
            pela("ally.pela", 143_000_000, 90_000, 500),
            march_7th("ally.march", 142_000_000, 90_000, 500),
            herta("ally.herta", 141_000_000, 90_000, 500),
            hook("ally.hook", 140_000_000, 90_000, 2_000),
        ],
        &[vec![
            enemy("enemy.boss", "8033010", 80),
            enemy("enemy.target", "8001010", 80),
        ]],
        11,
        5,
    )
    .unwrap();
    let mut break_battle = Battle::start(&break_plan, LogMode::Detailed);

    let mut boss_turn2_done = false;
    let mut hook_stole_3_pp = false;
    let mut boosted_hook_dmg: Option<u32> = None;

    for _ in 0..30 {
        let prev = break_battle.events().len();
        let (actor_id, cmd) = team_leader_choose_break_cmd(&break_battle, hook_stole_3_pp);
        break_battle.apply(&cmd).unwrap();

        let new_events = &break_battle.events()[prev..];
        let boss_turns_total = break_battle
            .events()
            .iter()
            .filter(|e| {
                e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
            })
            .count();
        if boss_turns_total >= 2 {
            boss_turn2_done = true;
        }
        let _ = boss_turn2_done;
        if !hook_stole_3_pp
            && new_events.iter().any(|e| {
                e.source_id.as_deref() == Some("enemy.boss")
                    && e.target_id.as_deref() == Some("ally.hook")
                    && e.kind == EventKind::StatusApplied(StatusKind::EnemyEnhanced)
            })
        {
            hook_stole_3_pp = true;
            continue;
        }
        if hook_stole_3_pp && actor_id == "ally.hook" {
            boosted_hook_dmg = new_events.iter().find_map(|e| match e.kind {
                EventKind::Damage {
                    kind: DamageKind::Direct,
                    amount,
                    ..
                } if e.source_id.as_deref() == Some("ally.hook")
                    && e.target_id.as_deref() == Some("enemy.target") =>
                {
                    Some(amount)
                }
                _ => None,
            });
            if boosted_hook_dmg.is_some() {
                break;
            }
        }
    }

    assert!(
        hook_stole_3_pp,
        "Hook must steal 3 Performance Points by breaking Team Leader"
    );
    let boosted = boosted_hook_dmg.expect("Hook boosted skill damage");
    assert!(
        boosted * 100 >= base_dmg * 245 && boosted * 100 <= base_dmg * 255,
        "3 stolen Performance Points must boost ally DMG by +150% (2.5x): base={base_dmg}, boosted={boosted}"
    );
    team_leader_assert_break_reset_turn3(&break_battle);
}

fn team_leader_assert_break_reset_turn3(break_battle: &Battle) {
    // Also verify Team Leader's Break reset (AIFlag <= 5 -> 9): find Turn 3 (the recovered turn right after Break)
    // and assert it did NOT unleash the 8-hit AoE Skill03!
    let t3_start = break_battle
        .events()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .nth(2)
        .map(|(idx, _)| idx)
        .expect("Team Leader must recover and take Turn 3");
    let t3_end = break_battle
        .events()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.source_id.as_deref() == Some("enemy.boss") && e.kind == EventKind::TurnStarted
        })
        .nth(3)
        .map(|(idx, _)| idx)
        .unwrap_or_else(|| break_battle.events().len());
    let turn3_total_hits = break_battle.events()[t3_start..t3_end]
        .iter()
        .filter(|e| {
            e.source_id.as_deref() == Some("enemy.boss")
                && matches!(
                    e.kind,
                    EventKind::Damage {
                        kind: DamageKind::Direct,
                        ..
                    }
                )
        })
        .count();
    assert_eq!(
        turn3_total_hits, 3,
        "Breaking Team Leader during Charge must reset AIFlag to 9 (Skill06 3-hit single + Skill02 Charge, not 8-hit AoE Skill03)"
    );
}
