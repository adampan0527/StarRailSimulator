//! Rotation planner using multi-policy baselines, rolling-horizon pilot search, and LNS refinement.

mod nrpa;

use std::{cmp::Reverse, num::NonZeroU32};

use super::{VictorySearch, VictorySolution, offensive_priority};
use crate::{Action, Battle, BattleError, Command, LogMode, Outcome, PreparedBattle};

const MAX_ROLLOUT_STEPS: usize = 240;

#[derive(Clone, Copy, Eq, PartialEq)]
enum RolloutPolicy {
    GreedyLowHp,
    GreedyBoss,
    HoldUltUnbroken,
    BreakFocus,
}

const ALL_POLICIES: [RolloutPolicy; 4] = [
    RolloutPolicy::GreedyLowHp,
    RolloutPolicy::GreedyBoss,
    RolloutPolicy::HoldUltUnbroken,
    RolloutPolicy::BreakFocus,
];

struct EvalScore {
    victory_av: u64,
    remaining_hp: u64,
}

impl EvalScore {
    fn worst() -> Self {
        Self {
            victory_av: u64::MAX,
            remaining_hp: u64::MAX,
        }
    }

    fn key(&self) -> (u64, u64) {
        (self.victory_av, self.remaining_hp)
    }
}

/// Searches for a minimum-AV winning command sequence across the entire battle horizon:
/// 1. Evaluates 4 diverse fast rollout policies (including boss-focus and hold-ult-until-break).
/// 2. Runs rolling-horizon pilot search across every decision step `t = 0..T`.
/// 3. Refines the best trajectory with 1-step multi-policy LNS and 2-step lookahead LNS.
pub fn plan_smart_rotation(
    plan: &PreparedBattle,
    budget: NonZeroU32,
) -> Result<VictorySearch, BattleError> {
    let mut result = VictorySearch {
        exact: false,
        evaluated: 0,
        budget: budget.get(),
        victory: None,
    };

    let start = Battle::start(plan, LogMode::Off);
    if start.outcome == Outcome::Victory {
        result.exact = true;
        result.victory = Some(VictorySolution {
            av_micros: start.av_micros,
            commands: Vec::new(),
        });
        return Ok(result);
    }
    if start.outcome != Outcome::Ongoing {
        result.exact = true;
        return Ok(result);
    }

    let best_policy = run_baseline_policies(&start, &mut result)?;
    let remaining = result.budget.saturating_sub(result.evaluated);
    let nrpa_budget = remaining.saturating_mul(3) / 4;
    let mut learned_policy = nrpa::PolicyMap::new();
    if nrpa_budget > 0 {
        let initial_bound = result.victory.as_ref().map_or(u64::MAX, |v| v.av_micros);
        let nrpa_best = nrpa::run_parallel_nrpa(&start, nrpa_budget, initial_bound)?;
        result.evaluated = result
            .evaluated
            .saturating_add(nrpa_best.evaluated)
            .min(result.budget);
        if nrpa_best.victory_av < u64::MAX {
            record_victory(&mut result, nrpa_best.victory_av, nrpa_best.commands);
            learned_policy = nrpa_best.policy;
        }
    }
    if result.victory.is_none() {
        run_pilot_pass(start.clone(), best_policy, &mut result)?;
    }
    run_lns_refinement(&start, best_policy, &learned_policy, &mut result)?;

    Ok(result)
}

fn run_baseline_policies(
    start: &Battle<'_>,
    result: &mut VictorySearch,
) -> Result<RolloutPolicy, BattleError> {
    let mut best_policy = RolloutPolicy::GreedyLowHp;
    let mut best_score = EvalScore::worst();
    for policy in ALL_POLICIES {
        if result.evaluated >= result.budget {
            break;
        }
        let score = rollout_with_policy(start.clone(), &[], policy, result, false)?;
        if score.key() < best_score.key() {
            best_score = score;
            best_policy = policy;
        }
    }
    Ok(best_policy)
}

fn run_pilot_pass(
    mut battle: Battle<'_>,
    policy: RolloutPolicy,
    result: &mut VictorySearch,
) -> Result<(), BattleError> {
    let mut prefix = Vec::new();
    for _ in 0..MAX_ROLLOUT_STEPS {
        if battle.outcome != Outcome::Ongoing || result.evaluated >= result.budget {
            break;
        }
        if result
            .victory
            .as_ref()
            .is_some_and(|best| battle.av_micros >= best.av_micros)
        {
            break;
        }
        let (actions, _) = pruned_actions(&battle);
        if actions.is_empty() {
            break;
        }
        if actions.len() == 1 {
            let only = actions.into_iter().next().unwrap();
            result.evaluated += 1;
            battle.apply(&only)?;
            prefix.push(only);
            if battle.outcome == Outcome::Victory {
                record_victory(result, battle.av_micros, prefix);
                break;
            }
            continue;
        }

        let Some(chosen) = choose_pilot_action(&battle, &prefix, &actions, policy, result)? else {
            break;
        };
        if result.evaluated >= result.budget {
            break;
        }
        result.evaluated += 1;
        battle.apply(&chosen)?;
        prefix.push(chosen);
        if battle.outcome == Outcome::Victory {
            record_victory(result, battle.av_micros, prefix);
            break;
        }
    }
    Ok(())
}

fn choose_pilot_action(
    battle: &Battle<'_>,
    prefix: &[Command],
    actions: &[Command],
    policy: RolloutPolicy,
    result: &mut VictorySearch,
) -> Result<Option<Command>, BattleError> {
    let has_ult = actions.iter().any(|cmd| is_ultimate(cmd.action));
    let mut best_action: Option<Command> = None;
    let mut best_score = EvalScore::worst();
    let mut branch_prefix = Vec::with_capacity(prefix.len() + 1);
    branch_prefix.extend_from_slice(prefix);

    for action in actions {
        if result.evaluated >= result.budget {
            break;
        }
        let mut next = battle.clone();
        result.evaluated += 1;
        next.apply(action)?;

        if next.outcome == Outcome::Victory {
            branch_prefix.push(action.clone());
            record_victory(result, next.av_micros, branch_prefix.clone());
            branch_prefix.pop();
            let score = EvalScore {
                victory_av: next.av_micros,
                remaining_hp: 0,
            };
            if score.key() < best_score.key() {
                best_score = score;
                best_action = Some(action.clone());
            }
            continue;
        }
        if next.outcome != Outcome::Ongoing
            || result
                .victory
                .as_ref()
                .is_some_and(|best| next.av_micros >= best.av_micros)
        {
            continue;
        }

        branch_prefix.push(action.clone());
        let mut score = rollout_with_policy(next.clone(), &branch_prefix, policy, result, true)?;
        if has_ult
            && !is_ultimate(action.action)
            && policy != RolloutPolicy::HoldUltUnbroken
            && result.evaluated < result.budget
        {
            let hold_score = rollout_with_policy(
                next,
                &branch_prefix,
                RolloutPolicy::HoldUltUnbroken,
                result,
                true,
            )?;
            if hold_score.key() < score.key() {
                score = hold_score;
            }
        }
        branch_prefix.pop();

        if score.key() < best_score.key() {
            best_score = score;
            best_action = Some(action.clone());
        }
    }

    Ok(best_action)
}

fn run_lns_refinement(
    start: &Battle<'_>,
    policy: RolloutPolicy,
    learned: &nrpa::PolicyMap,
    result: &mut VictorySearch,
) -> Result<(), BattleError> {
    while result.evaluated < result.budget {
        let Some(current_best) = result
            .victory
            .as_ref()
            .map(|v| (v.av_micros, v.commands.clone()))
        else {
            break;
        };
        let improved = lns_one_step_pass(start, &current_best.1, learned, result)?;
        if improved {
            continue;
        }
        if result.evaluated >= result.budget {
            break;
        }
        let improved_two = lns_two_step_pass(start, &current_best.1, policy, learned, result)?;
        if !improved_two {
            break;
        }
    }
    Ok(())
}

fn lns_one_step_pass(
    start: &Battle<'_>,
    base_commands: &[Command],
    learned: &nrpa::PolicyMap,
    result: &mut VictorySearch,
) -> Result<bool, BattleError> {
    let start_best_av = result.victory.as_ref().map_or(u64::MAX, |v| v.av_micros);
    let mut battle = start.clone();
    let mut prefix = Vec::with_capacity(base_commands.len());

    for base_cmd in base_commands {
        if battle.outcome != Outcome::Ongoing || result.evaluated >= result.budget {
            break;
        }
        let (actions, _) = pruned_actions(&battle);
        for alt in actions {
            if same_choice(&alt, base_cmd) || result.evaluated >= result.budget {
                continue;
            }
            let mut next = battle.clone();
            result.evaluated += 1;
            next.apply(&alt)?;
            prefix.push(alt);
            if next.outcome == Outcome::Victory {
                record_victory(result, next.av_micros, prefix.clone());
            } else if next.outcome == Outcome::Ongoing
                && result
                    .victory
                    .as_ref()
                    .is_none_or(|best| next.av_micros < best.av_micros)
            {
                if !learned.is_empty() && result.evaluated < result.budget {
                    rollout_with_learned(next.clone(), &prefix, learned, result)?;
                }
                for policy in ALL_POLICIES {
                    if result.evaluated >= result.budget {
                        break;
                    }
                    rollout_with_policy(next.clone(), &prefix, policy, result, true)?;
                }
            }
            prefix.pop();
            if result
                .victory
                .as_ref()
                .is_some_and(|best| best.av_micros < start_best_av)
            {
                return Ok(true);
            }
        }
        if result.evaluated >= result.budget {
            break;
        }
        result.evaluated += 1;
        battle.apply(base_cmd)?;
        prefix.push(base_cmd.clone());
    }
    Ok(false)
}

fn lns_two_step_pass(
    start: &Battle<'_>,
    base_commands: &[Command],
    policy: RolloutPolicy,
    learned: &nrpa::PolicyMap,
    result: &mut VictorySearch,
) -> Result<bool, BattleError> {
    let start_best_av = result.victory.as_ref().map_or(u64::MAX, |v| v.av_micros);
    let mut battle = start.clone();
    let mut prefix = Vec::with_capacity(base_commands.len());

    for base_cmd in base_commands {
        if battle.outcome != Outcome::Ongoing || result.evaluated >= result.budget {
            break;
        }
        let (first_actions, _) = pruned_actions(&battle);
        for a1 in first_actions {
            if same_choice(&a1, base_cmd) || result.evaluated >= result.budget {
                continue;
            }
            let mut b1 = battle.clone();
            result.evaluated += 1;
            b1.apply(&a1)?;
            if b1.outcome != Outcome::Ongoing
                || result
                    .victory
                    .as_ref()
                    .is_some_and(|best| b1.av_micros >= best.av_micros)
            {
                continue;
            }
            prefix.push(a1);
            let (second_actions, _) = pruned_actions(&b1);
            for a2 in second_actions {
                if result.evaluated >= result.budget {
                    break;
                }
                let mut b2 = b1.clone();
                result.evaluated += 1;
                b2.apply(&a2)?;
                prefix.push(a2);
                if b2.outcome == Outcome::Victory {
                    record_victory(result, b2.av_micros, prefix.clone());
                } else if b2.outcome == Outcome::Ongoing
                    && result
                        .victory
                        .as_ref()
                        .is_none_or(|best| b2.av_micros < best.av_micros)
                {
                    if !learned.is_empty() {
                        rollout_with_learned(b2, &prefix, learned, result)?;
                    } else {
                        rollout_with_policy(b2, &prefix, policy, result, true)?;
                    }
                }
                prefix.pop();
                if result
                    .victory
                    .as_ref()
                    .is_some_and(|best| best.av_micros < start_best_av)
                {
                    return Ok(true);
                }
            }
            prefix.pop();
        }
        if result.evaluated >= result.budget {
            break;
        }
        result.evaluated += 1;
        battle.apply(base_cmd)?;
        prefix.push(base_cmd.clone());
    }
    Ok(false)
}

fn rollout_with_learned(
    mut battle: Battle<'_>,
    prefix: &[Command],
    learned: &nrpa::PolicyMap,
    result: &mut VictorySearch,
) -> Result<(), BattleError> {
    let mut suffix = Vec::new();
    for _ in 0..MAX_ROLLOUT_STEPS {
        if battle.outcome != Outcome::Ongoing || result.evaluated >= result.budget {
            break;
        }
        if result
            .victory
            .as_ref()
            .is_some_and(|best| battle.av_micros >= best.av_micros)
        {
            break;
        }
        let Some(command) = nrpa::pick_policy_action(&battle, learned) else {
            break;
        };
        result.evaluated += 1;
        battle.apply(&command)?;
        suffix.push(command);
    }
    if battle.outcome == Outcome::Victory {
        let av = battle.av_micros;
        if result
            .victory
            .as_ref()
            .is_none_or(|best| av < best.av_micros)
        {
            let mut full = Vec::with_capacity(prefix.len() + suffix.len());
            full.extend_from_slice(prefix);
            full.extend(suffix);
            record_victory(result, av, full);
        }
    }
    Ok(())
}

fn rollout_with_policy(
    mut battle: Battle<'_>,
    prefix: &[Command],
    policy: RolloutPolicy,
    result: &mut VictorySearch,
    prune_by_best: bool,
) -> Result<EvalScore, BattleError> {
    let mut suffix = Vec::new();
    for _ in 0..MAX_ROLLOUT_STEPS {
        if battle.outcome != Outcome::Ongoing || result.evaluated >= result.budget {
            break;
        }
        if prune_by_best
            && result
                .victory
                .as_ref()
                .is_some_and(|best| battle.av_micros >= best.av_micros)
        {
            break;
        }
        let actions = battle.legal_actions();
        let Some(command) = actions
            .into_iter()
            .min_by_key(|cmd| policy_action_key(&battle, cmd, policy))
        else {
            break;
        };
        result.evaluated += 1;
        battle.apply(&command)?;
        suffix.push(command);
    }

    if battle.outcome == Outcome::Victory {
        let av = battle.av_micros;
        if result
            .victory
            .as_ref()
            .is_none_or(|best| av < best.av_micros)
        {
            let mut full = Vec::with_capacity(prefix.len() + suffix.len());
            full.extend_from_slice(prefix);
            full.extend(suffix);
            record_victory(result, av, full);
        }
        return Ok(EvalScore {
            victory_av: av,
            remaining_hp: 0,
        });
    }

    Ok(EvalScore {
        victory_av: u64::MAX,
        remaining_hp: remaining_enemy_hp(&battle),
    })
}

fn policy_action_key(battle: &Battle<'_>, command: &Command, policy: RolloutPolicy) -> (u8, u64) {
    let base_prio = offensive_priority(battle, command);
    let target = enemy_index(battle, command);
    match policy {
        RolloutPolicy::GreedyLowHp => {
            let hp = target.map_or(u64::MAX, |u| u64::from(battle.units[u].hp));
            (base_prio, hp)
        }
        RolloutPolicy::GreedyBoss => {
            let inv_max_hp = target.map_or(u64::MAX, |u| {
                u64::MAX - u64::from(battle.effective_max_hp(u))
            });
            (base_prio, inv_max_hp)
        }
        RolloutPolicy::HoldUltUnbroken => {
            let boss_unbroken = primary_boss_unbroken(battle);
            let prio = if boss_unbroken && is_ultimate(command.action) && base_prio == 0 {
                10
            } else {
                base_prio
            };
            let target_key = target.map_or(u64::MAX, |u| {
                let t = battle.units[u].toughness;
                if t > 0 {
                    u64::from(t)
                } else {
                    1_000_000_u64.saturating_sub(u64::from(battle.units[u].hp).min(999_999))
                }
            });
            (prio, target_key)
        }
        RolloutPolicy::BreakFocus => {
            let target_key = target.map_or(u64::MAX, |u| {
                let t = battle.units[u].toughness;
                if t > 0 {
                    u64::from(t)
                } else {
                    1_000_000_u64.saturating_sub(u64::from(battle.effective_max_hp(u)).min(999_999))
                }
            });
            (base_prio, target_key)
        }
    }
}

fn primary_boss_unbroken(battle: &Battle<'_>) -> bool {
    battle
        .enemies()
        .filter(|&u| battle.units[u].hp > 0 && battle.is_targetable(u))
        .max_by_key(|&u| battle.effective_max_hp(u))
        .is_some_and(|boss| battle.units[boss].toughness > 0)
}

fn enemy_index(battle: &Battle<'_>, command: &Command) -> Option<usize> {
    let id = command.target_id.as_deref()?;
    battle
        .enemies()
        .find(|&unit| battle.plan.units[unit].id == id)
}

fn is_ultimate(action: Action) -> bool {
    matches!(action, Action::Ultimate | Action::EnhancedUltimate)
}

fn same_choice(a: &Command, b: &Command) -> bool {
    a.actor_id == b.actor_id && a.action == b.action && a.target_id == b.target_id
}

/// Keeps all ally-targeted / untargeted actions and prunes enemy targets to strategically
/// distinct candidates when more than 3 enemies are alive.
fn pruned_actions(battle: &Battle<'_>) -> (Vec<Command>, bool) {
    let actions = battle.legal_actions();
    let living: Vec<usize> = battle
        .enemies()
        .filter(|&unit| battle.units[unit].hp > 0 && battle.is_targetable(unit))
        .collect();
    let (mut kept, did_prune) = if living.len() <= 3 {
        (actions, false)
    } else {
        let strategic = strategic_enemy_ids(battle, &living);
        let original_len = actions.len();
        let filtered: Vec<Command> = actions
            .into_iter()
            .filter(|command| {
                let Some(target_id) = command.target_id.as_deref() else {
                    return true;
                };
                let is_enemy = living
                    .iter()
                    .any(|&unit| battle.plan.units[unit].id == target_id);
                !is_enemy || strategic.contains(&target_id)
            })
            .collect();
        let did_prune = filtered.len() < original_len;
        (filtered, did_prune)
    };

    kept.sort_by_key(|command| {
        let prio = offensive_priority(battle, command);
        let target_hp = enemy_index(battle, command).map_or(u32::MAX, |u| battle.units[u].hp);
        (prio, Reverse(is_ultimate(command.action)), target_hp)
    });
    (kept, did_prune)
}

fn strategic_enemy_ids<'a>(battle: &'a Battle<'_>, living: &[usize]) -> Vec<&'a str> {
    let mut picks = Vec::with_capacity(5);
    if let Some(&boss) = living
        .iter()
        .max_by_key(|&&unit| battle.effective_max_hp(unit))
    {
        picks.push(boss);
    }
    if let Some(&lowest_hp) = living.iter().min_by_key(|&&unit| battle.units[unit].hp) {
        picks.push(lowest_hp);
    }
    if let Some(&lowest_toughness) = living
        .iter()
        .filter(|&&unit| battle.units[unit].toughness > 0)
        .min_by_key(|&&unit| battle.units[unit].toughness)
    {
        picks.push(lowest_toughness);
    }
    if let Some(&broken_boss) = living
        .iter()
        .filter(|&&unit| battle.units[unit].toughness == 0)
        .max_by_key(|&&unit| battle.units[unit].hp)
    {
        picks.push(broken_boss);
    }
    picks.push(living[living.len() / 2]);
    picks.sort_unstable();
    picks.dedup();
    picks
        .into_iter()
        .map(|unit| battle.plan.units[unit].id.as_str())
        .collect()
}

fn remaining_enemy_hp(battle: &Battle<'_>) -> u64 {
    let current: u64 = battle
        .enemies()
        .filter(|&unit| battle.units[unit].hp > 0)
        .map(|unit| {
            let state = &battle.units[unit];
            let max_phases = match &battle.plan.units[unit].kit {
                crate::battle::Kit::OfficialEnemy(kit) => kit.max_boss_phases(),
                _ => 1,
            };
            let current_phase = if max_phases > 1 {
                state.enemy_state.boss_phase.max(1)
            } else {
                1
            };
            let extra_phases = u64::from(max_phases.saturating_sub(current_phase));
            u64::from(state.hp).saturating_add(
                extra_phases.saturating_mul(u64::from(battle.effective_max_hp(unit))),
            )
        })
        .sum();
    let future: u64 = (battle.enemies().end..battle.plan.units.len())
        .map(|unit| {
            let max_phases = match &battle.plan.units[unit].kit {
                crate::battle::Kit::OfficialEnemy(kit) => kit.max_boss_phases(),
                _ => 1,
            };
            u64::from(max_phases).saturating_mul(u64::from(battle.plan.units[unit].stats.hp))
        })
        .sum();
    current.saturating_add(future)
}

fn record_victory(result: &mut VictorySearch, av_micros: u64, commands: Vec<Command>) {
    if result
        .victory
        .as_ref()
        .is_none_or(|best| av_micros < best.av_micros)
    {
        result.victory = Some(VictorySolution {
            av_micros,
            commands,
        });
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::{RolloutPolicy, plan_smart_rotation};
    use crate::{Battle, LogMode, Outcome, PreparedBattle, Session};

    const EXAMPLE_SESSION: &str =
        include_str!("../../../../../contracts/battle-session.v1.example.json");

    #[test]
    fn plans_replayable_victory_for_example_encounter() {
        let session = Session::from_json(EXAMPLE_SESSION).unwrap();
        let plan = PreparedBattle::new(&session.input).unwrap();
        let search = plan_smart_rotation(&plan, NonZeroU32::new(600).unwrap()).unwrap();
        let victory = search
            .victory
            .expect("expected a winning rotation for example encounter");
        assert!(search.evaluated <= search.budget);
        let replayed = Battle::replay(&plan, &victory.commands, LogMode::Detailed).unwrap();
        assert_eq!(replayed.outcome(), Outcome::Victory);
        assert_eq!(replayed.snapshot().av_micros, victory.av_micros);
    }

    #[test]
    fn planner_matches_or_beats_greedy_baseline_within_budget() {
        let session = Session::from_json(EXAMPLE_SESSION).unwrap();
        let plan = PreparedBattle::new(&session.input).unwrap();
        let mut greedy = super::VictorySearch {
            exact: false,
            evaluated: 0,
            budget: 600,
            victory: None,
        };
        super::rollout_with_policy(
            Battle::start(&plan, LogMode::Off),
            &[],
            RolloutPolicy::GreedyLowHp,
            &mut greedy,
            false,
        )
        .unwrap();
        let greedy_av = greedy
            .victory
            .expect("greedy baseline should win")
            .av_micros;

        let search = plan_smart_rotation(&plan, NonZeroU32::new(600).unwrap()).unwrap();
        let best_av = search.victory.expect("planner should win").av_micros;
        assert!(best_av <= greedy_av);
        assert!(search.evaluated <= search.budget);
    }

    #[test]
    fn prunes_non_strategic_enemy_targets_when_five_enemies_alive() {
        let session = Session::from_json(EXAMPLE_SESSION).unwrap();
        let mut input = session.input.clone();
        let template = input.waves[0][0].clone();
        input.waves = vec![
            (0..5)
                .map(|i| {
                    let mut enemy = template.clone();
                    enemy.unit_id = format!("enemy_{i}");
                    enemy
                })
                .collect(),
        ];
        let plan = PreparedBattle::new(&input).unwrap();
        let battle = Battle::start(&plan, LogMode::Off);
        let (pruned, did_prune) = super::pruned_actions(&battle);
        let legal = battle.legal_actions();
        assert!(did_prune);
        assert!(pruned.len() < legal.len());
        assert!(!pruned.is_empty());
    }
}
