//! Herta Space Station enemy region dispatcher (Fragmentum, Voidranger, and Swarm families).
//! Dispatches kit construction, AI selection, skill resolution, and lifecycle hooks to family submodules.

mod fragmentum;
mod swarm;
mod voidranger;

use crate::{BattleError, battle::Battle};

use super::{
    EnemyTurnFlow,
    catalog::RawEnemy,
    kit::EliteKitSpec,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Fragmentum(fragmentum::Ai),
    Voidranger(voidranger::Ai),
    Swarm(swarm::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    Swarm(swarm::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = fragmentum::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = voidranger::build_kit(raw)? {
        return Ok(Some(spec));
    }
    swarm::build_kit(raw)
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::Fragmentum(kind) => fragmentum::select_skill(kind, state),
        Ai::Voidranger(kind) => voidranger::select_skill(kind, state, ctx),
        Ai::Swarm(kind) => swarm::select_skill(kind, state, ctx),
    }
}

/// Applies region-specific Weakness Break state updates.
/// Returns `Some(had_enhanced)` if handled explicitly, or `None` to use default elite break reset.
pub(in crate::battle) fn on_weakness_broken(ai: Ai, state: &mut EnemyRuntimeState) -> Option<bool> {
    match ai {
        Ai::Fragmentum(kind) => fragmentum::on_weakness_broken(kind, state),
        Ai::Voidranger(kind) => voidranger::on_weakness_broken(kind),
        Ai::Swarm(kind) => swarm::on_weakness_broken(kind, state),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_herta_station_skill(
        &mut self,
        actor: usize,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::Swarm(swarm_skill) => self.resolve_swarm_skill(actor, swarm_skill),
        }
    }
}
