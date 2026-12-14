//! Nested Rollout Policy Adaptation (NRPA) with shared AV bounds and policy export.

use std::{
    collections::HashMap,
    sync::atomic::{AtomicU64, Ordering},
    thread,
};

use super::{
    MAX_ROLLOUT_STEPS, offensive_priority, primary_boss_unbroken, pruned_actions,
    remaining_enemy_hp,
};
use crate::{Action, Battle, BattleError, Command, Outcome};

const NRPA_LEVEL: u8 = 2;
const NRPA_ITERATIONS: usize = 16;
const NRPA_ALPHA: f64 = 1.0;
const WARM_DECAY: f64 = 0.4;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) struct ActionCode {
    wave: u8,
    av_bucket: u16,
    sp: u8,
    boss_broken: bool,
    actor: u8,
    action: u8,
    target: u8,
}

pub(super) type PolicyMap = HashMap<ActionCode, f64>;

struct TraceStep {
    codes: Vec<ActionCode>,
    priors: Vec<f64>,
    chosen: usize,
}

pub(super) struct NrpaBest {
    pub victory_av: u64,
    pub remaining_hp: u64,
    pub commands: Vec<Command>,
    pub policy: PolicyMap,
    pub evaluated: u32,
}

impl NrpaBest {
    fn worst() -> Self {
        Self {
            victory_av: u64::MAX,
            remaining_hp: u64::MAX,
            commands: Vec::new(),
            policy: HashMap::new(),
            evaluated: 0,
        }
    }

    fn key(&self) -> (u64, u64) {
        (self.victory_av, self.remaining_hp)
    }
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

    fn next_f64(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1_u64 << 53) as f64);
        ((self.next_u64() >> 11) as f64) * SCALE
    }
}

/// Runs parallel multi-seed NRPA workers sharing a live atomic AV upper bound.
pub(super) fn run_parallel_nrpa(
    start: &Battle<'_>,
    total_budget: u32,
    initial_best_av: u64,
) -> Result<NrpaBest, BattleError> {
    if total_budget == 0 {
        return Ok(NrpaBest::worst());
    }
    let workers = if total_budget >= 8_000 {
        thread::available_parallelism()
            .map(|n| n.get().clamp(1, 6))
            .unwrap_or(1)
    } else {
        1
    };
    let per_worker = (total_budget / workers as u32).max(1);
    let global_best_av = AtomicU64::new(initial_best_av);

    let results: Vec<Result<NrpaBest, BattleError>> = if workers == 1 {
        vec![run_worker(start, per_worker, 0, &global_best_av)]
    } else {
        thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|worker_id| {
                    let bound = &global_best_av;
                    scope.spawn(move || run_worker(start, per_worker, worker_id, bound))
                })
                .collect();
            handles
                .into_iter()
                .map(|h| h.join().expect("NRPA worker panicked"))
                .collect()
        })
    };

    let mut overall = NrpaBest::worst();
    let mut total_eval = 0_u32;
    for res in results {
        let best = res?;
        total_eval = total_eval.saturating_add(best.evaluated);
        if best.key() < overall.key() {
            overall = best;
        }
    }
    overall.evaluated = total_eval.min(total_budget);
    Ok(overall)
}

/// Picks the highest-scoring legal action under a learned NRPA policy (greedy argmax).
pub(super) fn pick_policy_action(battle: &Battle<'_>, policy: &PolicyMap) -> Option<Command> {
    let (actions, _) = pruned_actions(battle);
    if actions.is_empty() {
        return None;
    }
    let boss_broken = !primary_boss_unbroken(battle);
    actions.into_iter().max_by(|a, b| {
        let sa = prior_weight(battle, a)
            + policy
                .get(&encode_action(battle, a, boss_broken))
                .copied()
                .unwrap_or(0.0);
        let sb = prior_weight(battle, b)
            + policy
                .get(&encode_action(battle, b, boss_broken))
                .copied()
                .unwrap_or(0.0);
        sa.total_cmp(&sb)
    })
}

fn run_worker(
    start: &Battle<'_>,
    budget: u32,
    worker_id: usize,
    global_best_av: &AtomicU64,
) -> Result<NrpaBest, BattleError> {
    let seed = 0x9E37_79B9_7F4A_7C15_u64
        ^ ((worker_id as u64)
            .wrapping_add(1)
            .wrapping_mul(0xBF58_476D_1CE4_E5B9));
    let mut rng = FastRng(seed);
    let mut evaluated = 0_u32;
    let mut best = NrpaBest::worst();
    let temp = 0.80 + 0.15 * (worker_id % 4) as f64;
    let mut scratch = Vec::with_capacity(32);
    let mut restart = 0_usize;

    while evaluated < budget {
        let mut policy = if restart > 0 && worker_id.is_multiple_of(2) && !best.policy.is_empty() {
            let mut warm = best.policy.clone();
            for weight in warm.values_mut() {
                *weight *= WARM_DECAY;
            }
            warm
        } else {
            HashMap::with_capacity(256)
        };
        restart += 1;
        let (mut candidate, _trace, final_policy) = nrpa_search(
            start,
            NRPA_LEVEL,
            std::mem::take(&mut policy),
            temp,
            budget,
            &mut evaluated,
            &mut rng,
            global_best_av,
            &mut scratch,
        )?;
        if candidate.key() < best.key() {
            candidate.policy = final_policy;
            best = candidate;
        }
    }
    best.evaluated = evaluated;
    Ok(best)
}

#[allow(clippy::too_many_arguments)]
fn nrpa_search(
    start: &Battle<'_>,
    level: u8,
    mut policy: PolicyMap,
    temp: f64,
    budget: u32,
    evaluated: &mut u32,
    rng: &mut FastRng,
    global_best_av: &AtomicU64,
    scratch: &mut Vec<f64>,
) -> Result<(NrpaBest, Vec<TraceStep>, PolicyMap), BattleError> {
    if level == 0 {
        let (best, trace) = playout(
            start,
            &policy,
            temp,
            budget,
            evaluated,
            rng,
            global_best_av,
            scratch,
        )?;
        return Ok((best, trace, policy));
    }

    let mut best = NrpaBest::worst();
    let mut best_trace = Vec::new();
    let mut best_policy = HashMap::new();

    for _ in 0..NRPA_ITERATIONS {
        if *evaluated >= budget {
            break;
        }
        let (candidate, trace, child_policy) = nrpa_search(
            start,
            level - 1,
            policy.clone(),
            temp,
            budget,
            evaluated,
            rng,
            global_best_av,
            scratch,
        )?;
        if candidate.key() <= best.key() && !trace.is_empty() {
            best = candidate;
            best_trace = trace;
            best_policy = child_policy;
        }
        if !best_trace.is_empty() {
            adapt_policy(&mut policy, &best_trace, temp, scratch);
        }
    }

    if best_policy.is_empty() {
        best_policy = policy;
    }
    Ok((best, best_trace, best_policy))
}

#[allow(clippy::too_many_arguments)]
fn playout(
    start: &Battle<'_>,
    policy: &PolicyMap,
    temp: f64,
    budget: u32,
    evaluated: &mut u32,
    rng: &mut FastRng,
    global_best_av: &AtomicU64,
    scratch: &mut Vec<f64>,
) -> Result<(NrpaBest, Vec<TraceStep>), BattleError> {
    let mut battle = start.clone();
    let mut commands = Vec::with_capacity(64);
    let mut trace = Vec::with_capacity(64);

    for _ in 0..MAX_ROLLOUT_STEPS {
        if battle.outcome != Outcome::Ongoing || *evaluated >= budget {
            break;
        }
        let bound = global_best_av.load(Ordering::Relaxed);
        if battle.av_micros >= bound {
            break;
        }
        let (actions, _) = pruned_actions(&battle);
        if actions.is_empty() {
            break;
        }
        let (chosen, step) = if actions.len() == 1 {
            (0, None)
        } else {
            let (idx, step) = sample_action(&battle, &actions, policy, temp, rng, scratch);
            (idx, Some(step))
        };
        let command = actions[chosen].clone();
        *evaluated += 1;
        battle.apply(&command)?;
        commands.push(command);
        if let Some(step) = step {
            trace.push(step);
        }
    }

    if battle.outcome == Outcome::Victory {
        let av = battle.av_micros;
        global_best_av.fetch_min(av, Ordering::Relaxed);
        return Ok((
            NrpaBest {
                victory_av: av,
                remaining_hp: 0,
                commands,
                policy: HashMap::new(),
                evaluated: 0,
            },
            trace,
        ));
    }

    Ok((
        NrpaBest {
            victory_av: u64::MAX,
            remaining_hp: remaining_enemy_hp(&battle),
            commands,
            policy: HashMap::new(),
            evaluated: 0,
        },
        trace,
    ))
}

fn sample_action(
    battle: &Battle<'_>,
    actions: &[Command],
    policy: &PolicyMap,
    temp: f64,
    rng: &mut FastRng,
    logits: &mut Vec<f64>,
) -> (usize, TraceStep) {
    let boss_broken = !primary_boss_unbroken(battle);
    let mut codes = Vec::with_capacity(actions.len());
    let mut priors = Vec::with_capacity(actions.len());
    logits.clear();
    let mut max_logit = f64::NEG_INFINITY;

    for cmd in actions {
        let code = encode_action(battle, cmd, boss_broken);
        let prior = prior_weight(battle, cmd);
        let logit = (prior + policy.get(&code).copied().unwrap_or(0.0)) / temp;
        max_logit = max_logit.max(logit);
        codes.push(code);
        priors.push(prior);
        logits.push(logit);
    }

    let mut sum = 0.0;
    for logit in logits.iter_mut() {
        let e = (*logit - max_logit).exp();
        *logit = e;
        sum += e;
    }

    let threshold = rng.next_f64() * sum;
    let mut acc = 0.0;
    let mut chosen = actions.len() - 1;
    for (idx, &w) in logits.iter().enumerate() {
        acc += w;
        if acc >= threshold {
            chosen = idx;
            break;
        }
    }

    (
        chosen,
        TraceStep {
            codes,
            priors,
            chosen,
        },
    )
}

fn adapt_policy(policy: &mut PolicyMap, trace: &[TraceStep], temp: f64, logits: &mut Vec<f64>) {
    for step in trace {
        logits.clear();
        let mut max_logit = f64::NEG_INFINITY;
        for (&code, &prior) in step.codes.iter().zip(&step.priors) {
            let logit = (prior + policy.get(&code).copied().unwrap_or(0.0)) / temp;
            max_logit = max_logit.max(logit);
            logits.push(logit);
        }
        let mut sum = 0.0;
        for logit in logits.iter_mut() {
            let e = (*logit - max_logit).exp();
            *logit = e;
            sum += e;
        }
        *policy.entry(step.codes[step.chosen]).or_insert(0.0) += NRPA_ALPHA;
        for (idx, &code) in step.codes.iter().enumerate() {
            *policy.entry(code).or_insert(0.0) -= NRPA_ALPHA * (logits[idx] / sum);
        }
    }
}

fn encode_action(battle: &Battle<'_>, cmd: &Command, boss_broken: bool) -> ActionCode {
    let actor = battle
        .plan
        .units
        .iter()
        .position(|u| u.id == cmd.actor_id)
        .unwrap_or(255) as u8;
    let target = cmd
        .target_id
        .as_deref()
        .and_then(|id| battle.plan.units.iter().position(|u| u.id == id))
        .unwrap_or(255) as u8;
    let action = match cmd.action {
        Action::Basic => 0,
        Action::Skill => 1,
        Action::EnhancedSkill => 2,
        Action::Ultimate => 3,
        Action::EnhancedUltimate => 4,
        Action::AssistSkill => 5,
        Action::ElationSkill => 6,
    };
    ActionCode {
        wave: battle.wave_index.min(255) as u8,
        av_bucket: (battle.av_micros / 10_000_000).min(u64::from(u16::MAX)) as u16,
        sp: battle.skill_points,
        boss_broken,
        actor,
        action,
        target,
    }
}

fn prior_weight(battle: &Battle<'_>, cmd: &Command) -> f64 {
    match offensive_priority(battle, cmd) {
        0 => 0.8,
        1 => 0.55,
        2 => 0.35,
        3 => 0.15,
        _ => 0.0,
    }
}
