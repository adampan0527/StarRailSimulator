//! Jarilo-VI enemy region dispatcher (Belobog bosses, Silvermane, Automaton, Fragmentum).
//! Dispatches kit construction, AI selection, and skill resolution to family submodules.

pub(in crate::battle) mod automaton;
pub(in crate::battle) mod bosses;
pub(in crate::battle) mod fragmentum;
pub(in crate::battle) mod silvermane;

use crate::{BattleError, battle::Battle, rng::Rng};

use super::{
    EnemyTurnFlow,
    catalog::RawEnemy,
    kit::EliteKitSpec,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Boss(bosses::Ai),
    Silvermane(silvermane::Ai),
    Automaton(automaton::Ai),
    Fragmentum(fragmentum::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    Boss(bosses::Skill),
    Silvermane(silvermane::Skill),
    Automaton(automaton::Skill),
    Fragmentum(fragmentum::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = bosses::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = silvermane::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = automaton::build_kit(raw)? {
        return Ok(Some(spec));
    }
    fragmentum::build_kit(raw)
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::Boss(kind) => bosses::select_skill(kind, state, ctx),
        Ai::Silvermane(kind) => silvermane::select_skill(kind, state, ctx, rng),
        Ai::Automaton(kind) => automaton::select_skill(kind, state, ctx, rng),
        Ai::Fragmentum(kind) => fragmentum::select_skill(kind, state, ctx, rng),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_jarilo_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::Boss(s) => self.resolve_jarilo_boss_skill(actor, s),
            Skill::Silvermane(s) => self.resolve_silvermane_skill(actor, s),
            Skill::Automaton(s) => self.resolve_automaton_skill(actor, s),
            Skill::Fragmentum(s) => self.resolve_fragmentum_skill(actor, s),
        }
    }
}
