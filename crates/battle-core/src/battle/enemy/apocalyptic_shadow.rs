//! Apocalyptic Shadow enemy region dispatcher.
//! Dispatches kit construction, AI selection, and skill resolution to boss submodules.

pub(in crate::battle) mod amphoreus;
pub(in crate::battle) mod bosses_a;
pub(in crate::battle) mod bosses_b;
pub(in crate::battle) mod erxiang;
mod helpers;
pub(in crate::battle) mod penacony;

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
    Penacony(penacony::Ai),
    Amphoreus(amphoreus::Ai),
    Erxiang(erxiang::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    BossesA(bosses_a::Skill),
    BossesB(bosses_b::Skill),
    Penacony(penacony::Skill),
    Amphoreus(amphoreus::Skill),
    Erxiang(erxiang::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = bosses_a::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = bosses_b::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = penacony::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = amphoreus::build_kit(raw)? {
        return Ok(Some(spec));
    }
    erxiang::build_kit(raw)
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
        Ai::Penacony(kind) => penacony::select_skill(kind, state, ctx, rng),
        Ai::Amphoreus(kind) => amphoreus::select_skill(kind, state, ctx, rng),
        Ai::Erxiang(kind) => erxiang::select_skill(kind, state, ctx, rng),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_apocalyptic_shadow_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::BossesA(s) => self.resolve_as_bosses_a_skill(actor, kit, s),
            Skill::BossesB(s) => self.resolve_as_bosses_b_skill(actor, kit, s),
            Skill::Penacony(s) => self.resolve_as_penacony_skill(actor, kit, s),
            Skill::Amphoreus(s) => self.resolve_as_amphoreus_skill(actor, kit, s),
            Skill::Erxiang(s) => self.resolve_as_erxiang_skill(actor, kit, s),
        }
    }
}
