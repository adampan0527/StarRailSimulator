//! Jarilo-VI enemy region dispatcher (Belobog bosses, Silvermane, Automaton, Fragmentum).
//! Dispatches kit construction, AI selection, and skill resolution to family submodules.

pub(in crate::battle) mod bosses;

use crate::{BattleError, battle::Battle};

use super::{
    EnemyTurnFlow,
    catalog::RawEnemy,
    kit::EliteKitSpec,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Boss(bosses::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    Boss(bosses::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    bosses::build_kit(raw)
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::Boss(kind) => bosses::select_skill(kind, state, ctx),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_jarilo_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::Boss(boss_skill) => self.resolve_jarilo_boss_skill(actor, boss_skill),
        }
    }
}
