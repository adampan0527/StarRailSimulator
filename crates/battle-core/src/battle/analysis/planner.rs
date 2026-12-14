//! Rotation planner using Single-Player MCTS with action pruning and AV-bounded rollouts.

use std::{cmp::Reverse, num::NonZeroU32};

use super::{VictorySearch, VictorySolution, offensive_priority};
use crate::{Action, Battle, BattleError, Command, LogMode, Outcome, PreparedBattle};

const DEFAULT_SCALE_AV_MICROS: u64 = 400_000_000;
const MIN_SCALE_AV_MICROS: u64 = 100_000_000;
const EXPLORATION_C: f64 = 0.7;
const BEST_WEIGHT: f64 = 0.5;
const ROLLOUT_EXPLORE_PCT: u64 = 15;
const MAX_ROLLOUT_STEPS: usize = 200;

struct MctsNode<'a> {
    battle: Option<Battle<'a>>,
    parent: Option<usize>,
    command: Option<Command>,
    untried: Vec<Command>,
    children: Vec<usize>,
    visits: u32,
    reward_sum: f64,
    best_av: u64,
    exhausted: bool,
}

struct RolloutOutcome {
    reward: f64,
    victory_av: u64,
}

struct FastRng(u64);

impl FastRng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_usize(&mut self, upper: usize) -> usize {
        (self.next_u64() as usize) % upper
    }
}

/// Searches for a minimum-AV winning command sequence using a greedy rollout baseline
/// followed by Single-Player MCTS with strategic target pruning and AV upper-bound cutoffs.
pub fn plan_smart_rotation(
    plan: &PreparedBattle,
    budget: NonZeroU32,
) -> Result<VictorySearch, BattleError> {
    let mut result = VictorySearch {
        exact: true,
        evaluated: 0,
        budget: budget.get(),
        victory: None,
    };

    let start = Battle::start(plan, LogMode::Off);
    if start.outcome == Outcome::Victory {
        result.victory = Some(VictorySolution {
            av_micros: start.av_micros,
            commands: Vec::new(),
        });
        return Ok(result);
    }
    if start.outcome != Outcome::Ongoing {
        return Ok(result);
    }

    run_greedy_baseline(start.clone(), &mut result)?;
    let scale_av = result
        .victory
        .as_ref()
        .map_or(DEFAULT_SCALE_AV_MICROS, |best| {
            best.av_micros.max(MIN_SCALE_AV_MICROS)
        });

    let (root_actions, pruned) = pruned_actions(&start);
    if pruned {
        result.exact = false;
    }
    let mut nodes = vec![MctsNode {
        battle: Some(start),
        parent: None,
        command: None,
        untried: root_actions,
        children: Vec::new(),
        visits: 0,
        reward_sum: 0.0,
        best_av: u64::MAX,
        exhausted: false,
    }];
    let mut rng = FastRng(0x9E37_79B9_7F4A_7C15 ^ u64::from(budget.get()));

    while result.evaluated < result.budget && !nodes[0].exhausted {
        let selected = select_node(&nodes, scale_av);
        if nodes[selected].exhausted {
            mark_exhausted_upward(&mut nodes, selected);
            continue;
        }
        let Some((child, rollout_battle)) = expand_node(&mut nodes, selected, &mut result)? else {
            mark_exhausted_upward(&mut nodes, selected);
            continue;
        };
        let outcome = if let Some(battle) = rollout_battle {
            run_rollout(battle, &nodes, child, scale_av, &mut rng, &mut result)?
        } else {
            let av = nodes[child].best_av;
            RolloutOutcome {
                reward: av_to_reward(av, scale_av),
                victory_av: av,
            }
        };
        backpropagate(&mut nodes, child, outcome);
    }

    if !nodes[0].exhausted {
        result.exact = false;
    }
    Ok(result)
}

fn select_node(nodes: &[MctsNode<'_>], scale_av: u64) -> usize {
    let mut current = 0_usize;
    loop {
        let node = &nodes[current];
        if !node.untried.is_empty() || node.children.is_empty() {
            return current;
        }
        let parent_ln = f64::from(node.visits.max(1)).ln();
        let next = node
            .children
            .iter()
            .copied()
            .filter(|&child| !nodes[child].exhausted)
            .max_by(|&a, &b| {
                ucb_score(&nodes[a], parent_ln, scale_av)
                    .total_cmp(&ucb_score(&nodes[b], parent_ln, scale_av))
            });
        match next {
            Some(child) => current = child,
            None => return current,
        }
    }
}

fn ucb_score(node: &MctsNode<'_>, parent_ln: f64, scale_av: u64) -> f64 {
    if node.visits == 0 {
        return f64::INFINITY;
    }
    let visits = f64::from(node.visits);
    let mean = node.reward_sum / visits;
    let best = if node.best_av < u64::MAX {
        av_to_reward(node.best_av, scale_av)
    } else {
        mean
    };
    let exploit = (1.0 - BEST_WEIGHT) * mean + BEST_WEIGHT * best;
    let explore = EXPLORATION_C * (parent_ln / visits).sqrt();
    exploit + explore
}

fn expand_node<'a>(
    nodes: &mut Vec<MctsNode<'a>>,
    parent: usize,
    result: &mut VictorySearch,
) -> Result<Option<(usize, Option<Battle<'a>>)>, BattleError> {
    let Some(command) = nodes[parent].untried.pop() else {
        return Ok(None);
    };
    let Some(parent_battle) = nodes[parent].battle.as_ref() else {
        return Ok(None);
    };
    if result
        .victory
        .as_ref()
        .is_some_and(|best| parent_battle.av_micros >= best.av_micros)
    {
        nodes[parent].untried.clear();
        nodes[parent].battle = None;
        return Ok(None);
    }
    if result.evaluated >= result.budget {
        nodes[parent].untried.push(command);
        return Ok(None);
    }

    let mut next = parent_battle.clone();
    if nodes[parent].untried.is_empty() {
        nodes[parent].battle = None;
    }
    result.evaluated += 1;
    next.apply(&command)?;

    if result
        .victory
        .as_ref()
        .is_some_and(|best| next.av_micros >= best.av_micros)
    {
        return Ok(None);
    }

    let child_index = nodes.len();
    match next.outcome {
        Outcome::Victory => {
            let commands = reconstruct_commands(nodes, parent, Some(command.clone()), &[]);
            record_victory(result, next.av_micros, commands);
            nodes.push(MctsNode {
                battle: None,
                parent: Some(parent),
                command: Some(command),
                untried: Vec::new(),
                children: Vec::new(),
                visits: 0,
                reward_sum: 0.0,
                best_av: next.av_micros,
                exhausted: true,
            });
            nodes[parent].children.push(child_index);
            Ok(Some((child_index, None)))
        }
        Outcome::Defeat | Outcome::TurnLimit => {
            nodes.push(MctsNode {
                battle: None,
                parent: Some(parent),
                command: Some(command),
                untried: Vec::new(),
                children: Vec::new(),
                visits: 0,
                reward_sum: 0.0,
                best_av: u64::MAX,
                exhausted: true,
            });
            nodes[parent].children.push(child_index);
            Ok(Some((child_index, None)))
        }
        Outcome::Ongoing => {
            let (untried, pruned) = pruned_actions(&next);
            if pruned {
                result.exact = false;
            }
            let rollout_battle = next.clone();
            let exhausted = untried.is_empty();
            nodes.push(MctsNode {
                battle: (!exhausted).then_some(next),
                parent: Some(parent),
                command: Some(command),
                untried,
                children: Vec::new(),
                visits: 0,
                reward_sum: 0.0,
                best_av: u64::MAX,
                exhausted,
            });
            nodes[parent].children.push(child_index);
            Ok(Some((child_index, Some(rollout_battle))))
        }
    }
}

fn run_rollout(
    mut battle: Battle<'_>,
    nodes: &[MctsNode<'_>],
    leaf: usize,
    scale_av: u64,
    rng: &mut FastRng,
    result: &mut VictorySearch,
) -> Result<RolloutOutcome, BattleError> {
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
        let Some(command) = pick_rollout_action(&battle, rng) else {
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
            let commands = reconstruct_commands(nodes, leaf, None, &suffix);
            record_victory(result, av, commands);
        }
        return Ok(RolloutOutcome {
            reward: av_to_reward(av, scale_av),
            victory_av: av,
        });
    }

    Ok(RolloutOutcome {
        reward: partial_progress_reward(&battle),
        victory_av: u64::MAX,
    })
}

fn pick_rollout_action(battle: &Battle<'_>, rng: &mut FastRng) -> Option<Command> {
    let (actions, _) = pruned_actions(battle);
    if actions.is_empty() {
        return None;
    }
    if actions.len() > 1 && rng.next_u64() % 100 < ROLLOUT_EXPLORE_PCT {
        let idx = rng.next_usize(actions.len());
        return Some(actions[idx].clone());
    }
    actions
        .into_iter()
        .min_by_key(|command| greedy_action_key(battle, command))
}

fn backpropagate(nodes: &mut [MctsNode<'_>], start: usize, outcome: RolloutOutcome) {
    let mut current = Some(start);
    while let Some(index) = current {
        let all_done = nodes[index].untried.is_empty()
            && nodes[index]
                .children
                .iter()
                .all(|&child| nodes[child].exhausted);
        let node = &mut nodes[index];
        node.visits += 1;
        node.reward_sum += outcome.reward;
        if outcome.victory_av < node.best_av {
            node.best_av = outcome.victory_av;
        }
        if all_done {
            node.exhausted = true;
            node.battle = None;
        }
        current = node.parent;
    }
}

fn mark_exhausted_upward(nodes: &mut [MctsNode<'_>], start: usize) {
    let mut current = Some(start);
    while let Some(index) = current {
        let all_done = nodes[index].untried.is_empty()
            && nodes[index]
                .children
                .iter()
                .all(|&child| nodes[child].exhausted);
        if !all_done {
            break;
        }
        nodes[index].exhausted = true;
        nodes[index].battle = None;
        current = nodes[index].parent;
    }
}

/// Keeps all ally-targeted / untargeted actions and prunes enemy targets to strategically
/// distinct candidates (boss/highest max HP, lowest HP, lowest non-zero toughness, broken
/// highest-HP target, and center living enemy) when more than 3 enemies are alive.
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

    // Sort descending so Vec::pop() expands promising actions (and diverse action types) first.
    kept.sort_by_key(|command| Reverse(expansion_order_key(battle, command)));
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

fn expansion_order_key(battle: &Battle<'_>, command: &Command) -> (u8, u8, u32) {
    let (priority, target_hp) = greedy_action_key(battle, command);
    let kind_bucket = match command.action {
        Action::Ultimate | Action::EnhancedUltimate => 0,
        Action::Skill | Action::EnhancedSkill | Action::AssistSkill | Action::ElationSkill => 1,
        Action::Basic => 2,
    };
    (priority, kind_bucket, target_hp)
}

fn run_greedy_baseline(
    mut battle: Battle<'_>,
    result: &mut VictorySearch,
) -> Result<(), BattleError> {
    let mut commands = Vec::new();
    while battle.outcome == Outcome::Ongoing && result.evaluated < result.budget {
        let actions = battle.legal_actions();
        let Some(command) = actions
            .iter()
            .min_by_key(|command| greedy_action_key(&battle, command))
            .cloned()
        else {
            break;
        };
        result.evaluated += 1;
        battle.apply(&command)?;
        commands.push(command);
    }
    if battle.outcome == Outcome::Victory {
        record_victory(result, battle.av_micros, commands);
    }
    Ok(())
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

fn greedy_action_key(battle: &Battle<'_>, command: &Command) -> (u8, u32) {
    let target_hp = command
        .target_id
        .as_deref()
        .and_then(|id| {
            battle
                .enemies()
                .find(|&unit| battle.plan.units[unit].id == id)
        })
        .map_or(u32::MAX, |unit| battle.units[unit].hp);
    (offensive_priority(battle, command), target_hp)
}

fn av_to_reward(av_micros: u64, scale_av: u64) -> f64 {
    if av_micros == u64::MAX {
        return 0.0;
    }
    0.25 + 0.75 / (1.0 + (av_micros as f64) / (scale_av.max(1) as f64))
}

fn partial_progress_reward(battle: &Battle<'_>) -> f64 {
    let remaining: u64 = battle
        .enemies()
        .map(|unit| u64::from(battle.units[unit].hp))
        .sum::<u64>()
        + (battle.enemies().end..battle.plan.units.len())
            .map(|unit| u64::from(battle.plan.units[unit].stats.hp))
            .sum::<u64>();
    let lost = u64::from(battle.enemy_hp_lost);
    let total = remaining.saturating_add(lost).max(1);
    0.20 * (lost as f64 / total as f64)
}

fn reconstruct_commands(
    nodes: &[MctsNode<'_>],
    mut ancestor: usize,
    extra: Option<Command>,
    suffix: &[Command],
) -> Vec<Command> {
    let mut prefix = Vec::new();
    if let Some(command) = extra {
        prefix.push(command);
    }
    loop {
        if let Some(command) = &nodes[ancestor].command {
            prefix.push(command.clone());
        }
        let Some(parent) = nodes[ancestor].parent else {
            break;
        };
        ancestor = parent;
    }
    prefix.reverse();
    prefix.extend_from_slice(suffix);
    prefix
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;

    use super::plan_smart_rotation;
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
    fn mcts_matches_or_beats_greedy_baseline_within_budget() {
        let session = Session::from_json(EXAMPLE_SESSION).unwrap();
        let plan = PreparedBattle::new(&session.input).unwrap();
        let mut greedy = super::VictorySearch {
            exact: false,
            evaluated: 0,
            budget: 600,
            victory: None,
        };
        super::run_greedy_baseline(Battle::start(&plan, LogMode::Off), &mut greedy).unwrap();
        let greedy_av = greedy
            .victory
            .expect("greedy baseline should win")
            .av_micros;

        let search = plan_smart_rotation(&plan, NonZeroU32::new(600).unwrap()).unwrap();
        let best_av = search.victory.expect("mcts should win").av_micros;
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
