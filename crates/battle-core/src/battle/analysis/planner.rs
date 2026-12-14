use std::{cmp::Reverse, collections::HashSet, num::NonZeroU32};

use super::{VictorySearch, VictorySolution, offensive_priority};
use crate::{Battle, BattleError, Command, LogMode, Outcome, PreparedBattle};

const BEAM_WIDTH: usize = 20;
const DEFAULT_SCALE_AV_MICROS: u64 = 400_000_000;
const MIN_SCALE_AV_MICROS: u64 = 100_000_000;

struct PlanNode<'a> {
    battle: Option<Battle<'a>>,
    step: Option<(usize, Command)>,
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct StateSignature {
    wave_index: usize,
    av_micros: u64,
    remaining_hp: u64,
    skill_points: u8,
    ally_energy_milli: u64,
}

/// Searches for a minimum-AV winning command sequence using a greedy rollout baseline
/// followed by heuristic beam search bounded by `budget` applied commands.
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

    let mut nodes = vec![PlanNode {
        battle: Some(start),
        step: None,
    }];
    let mut frontier = vec![0_usize];

    'search: while !frontier.is_empty() {
        let mut candidates = Vec::new();
        for index in frontier {
            let Some(battle) = nodes[index].battle.take() else {
                continue;
            };
            if result
                .victory
                .as_ref()
                .is_some_and(|best| battle.av_micros >= best.av_micros)
            {
                continue;
            }
            for command in battle.legal_actions() {
                if result.evaluated >= result.budget {
                    result.exact = false;
                    break 'search;
                }
                result.evaluated += 1;
                let mut next = battle.clone();
                next.apply(&command)?;
                if result
                    .victory
                    .as_ref()
                    .is_some_and(|best| next.av_micros >= best.av_micros)
                {
                    continue;
                }
                match next.outcome {
                    Outcome::Victory => {
                        let commands = reconstruct_commands(&nodes, index, command);
                        result.victory = Some(VictorySolution {
                            av_micros: next.av_micros,
                            commands,
                        });
                    }
                    Outcome::Ongoing => {
                        let score = heuristic_score(&next, scale_av);
                        let sig = state_signature(&next);
                        let node_index = nodes.len();
                        nodes.push(PlanNode {
                            battle: Some(next),
                            step: Some((index, command)),
                        });
                        candidates.push((score, sig, node_index));
                    }
                    Outcome::Defeat | Outcome::TurnLimit => {}
                }
            }
        }

        candidates.sort_by_key(|&(score, _, _)| score);
        let mut seen = HashSet::with_capacity(BEAM_WIDTH * 2);
        let mut next_frontier = Vec::with_capacity(BEAM_WIDTH);
        for (_, sig, node_index) in candidates {
            if !seen.insert(sig) {
                nodes[node_index].battle = None;
                continue;
            }
            if next_frontier.len() < BEAM_WIDTH {
                next_frontier.push(node_index);
            } else {
                result.exact = false;
                nodes[node_index].battle = None;
            }
        }
        frontier = next_frontier;
    }

    Ok(result)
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
        result.victory = Some(VictorySolution {
            av_micros: battle.av_micros,
            commands,
        });
    }
    Ok(())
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

fn remaining_enemy_hp(battle: &Battle<'_>) -> u64 {
    let current: u64 = battle
        .enemies()
        .map(|unit| u64::from(battle.units[unit].hp))
        .sum();
    let future: u64 = (battle.enemies().end..battle.plan.units.len())
        .map(|unit| u64::from(battle.plan.units[unit].stats.hp))
        .sum();
    current + future
}

fn ally_energy_milli(battle: &Battle<'_>) -> u64 {
    battle
        .allies()
        .map(|unit| u64::from(battle.units[unit].energy_milli))
        .sum()
}

fn state_signature(battle: &Battle<'_>) -> StateSignature {
    StateSignature {
        wave_index: battle.wave_index,
        av_micros: battle.av_micros,
        remaining_hp: remaining_enemy_hp(battle),
        skill_points: battle.skill_points,
        ally_energy_milli: ally_energy_milli(battle),
    }
}

fn heuristic_score(
    battle: &Battle<'_>,
    scale_av: u64,
) -> (u64, u64, u64, Reverse<u64>, Reverse<u8>) {
    let remaining_hp = remaining_enemy_hp(battle);
    let total_hp = (remaining_hp + u64::from(battle.enemy_hp_lost)).max(1);
    let est_remaining_av =
        ((u128::from(remaining_hp) * u128::from(scale_av)) / u128::from(total_hp)) as u64;
    let est_total_av = battle.av_micros.saturating_add(est_remaining_av);
    (
        est_total_av,
        remaining_hp,
        battle.av_micros,
        Reverse(ally_energy_milli(battle)),
        Reverse(battle.skill_points),
    )
}

fn reconstruct_commands(
    nodes: &[PlanNode<'_>],
    mut ancestor: usize,
    last: Command,
) -> Vec<Command> {
    let mut commands = vec![last];
    while let Some((parent, command)) = &nodes[ancestor].step {
        commands.push(command.clone());
        ancestor = *parent;
    }
    commands.reverse();
    commands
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
        let replayed = Battle::replay(&plan, &victory.commands, LogMode::Detailed).unwrap();
        assert_eq!(replayed.outcome(), Outcome::Victory);
        assert_eq!(replayed.snapshot().av_micros, victory.av_micros);
    }
}
