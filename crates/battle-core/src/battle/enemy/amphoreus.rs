//! Amphoreus enemy region dispatcher (Aquila, Titans, Black Tide bosses).
//! Dispatches kit construction, AI selection, and skill resolution to family submodules.

pub(in crate::battle) mod aquila;
pub(in crate::battle) mod black_tide_bosses;
pub(in crate::battle) mod titans;

use crate::{BattleError, battle::Battle, rng::Rng};

use super::{
    EnemyTurnFlow, OfficialEnemyKit,
    catalog::RawEnemy,
    kit::EliteKitSpec,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Aquila(aquila::Ai),
    Titans(titans::Ai),
    BlackTideBosses(black_tide_bosses::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    Aquila(aquila::Skill),
    Titans(titans::Skill),
    BlackTideBosses(black_tide_bosses::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = aquila::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = titans::build_kit(raw)? {
        return Ok(Some(spec));
    }
    black_tide_bosses::build_kit(raw)
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::Aquila(kind) => aquila::select_skill(kind, state, ctx, rng),
        Ai::Titans(kind) => titans::select_skill(kind, state, ctx, rng),
        Ai::BlackTideBosses(kind) => black_tide_bosses::select_skill(kind, state, ctx, rng),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_amphoreus_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::Aquila(s) => self.resolve_aquila_skill(actor, kit, s),
            Skill::Titans(s) => self.resolve_titans_skill(actor, kit, s),
            Skill::BlackTideBosses(s) => self.resolve_black_tide_bosses_skill(actor, kit, s),
        }
    }
}
