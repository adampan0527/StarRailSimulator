//! Penacony enemy region dispatcher (Bosses, SweetDream Troupe, Order, Memory Zone Memes).
//! Dispatches kit construction, AI selection, and skill resolution to family submodules.

pub(in crate::battle) mod bosses_a;
pub(in crate::battle) mod bosses_b;

use crate::{BattleError, battle::Battle, rng::Rng};

use super::{
    EnemyTurnFlow, OfficialEnemyKit,
    catalog::RawEnemy,
    kit::EliteKitSpec,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    BossesA(bosses_a::Ai),
    BossesB(bosses_b::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    BossesA(bosses_a::Skill),
    BossesB(bosses_b::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = bosses_a::build_kit(raw)? {
        return Ok(Some(spec));
    }
    bosses_b::build_kit(raw)
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
    rng: &mut Rng,
) -> Option<usize> {
    match ai {
        Ai::BossesA(kind) => bosses_a::select_skill(kind, state, ctx, rng),
        Ai::BossesB(kind) => bosses_b::select_skill(kind, state, ctx, rng),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_penacony_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::BossesA(s) => self.resolve_bosses_a_skill(actor, s),
            Skill::BossesB(s) => self.resolve_bosses_b_skill(actor, kit, s),
        }
    }
}
