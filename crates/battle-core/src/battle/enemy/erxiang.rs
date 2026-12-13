//! Erxiang (二相乐园) enemy region dispatcher (Bosses, Elites, Minions).
//! Dispatches kit construction, AI selection, and skill resolution to family submodules.

pub(in crate::battle) mod bosses_a;
pub(in crate::battle) mod bosses_b;
pub(in crate::battle) mod elites_a;
pub(in crate::battle) mod elites_b;
mod helpers;
pub(in crate::battle) mod minions;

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
    ElitesA(elites_a::Ai),
    ElitesB(elites_b::Ai),
    Minions(minions::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    BossesA(bosses_a::Skill),
    BossesB(bosses_b::Skill),
    ElitesA(elites_a::Skill),
    ElitesB(elites_b::Skill),
    Minions(minions::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = bosses_a::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = bosses_b::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = elites_a::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = elites_b::build_kit(raw)? {
        return Ok(Some(spec));
    }
    minions::build_kit(raw)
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
        Ai::ElitesA(kind) => elites_a::select_skill(kind, state, ctx, rng),
        Ai::ElitesB(kind) => elites_b::select_skill(kind, state, ctx, rng),
        Ai::Minions(kind) => minions::select_skill(kind, state, ctx, rng),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_erxiang_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::BossesA(s) => self.resolve_erxiang_bosses_a_skill(actor, kit, s),
            Skill::BossesB(s) => self.resolve_erxiang_bosses_b_skill(actor, kit, s),
            Skill::ElitesA(s) => self.resolve_erxiang_elites_a_skill(actor, kit, s),
            Skill::ElitesB(s) => self.resolve_erxiang_elites_b_skill(actor, kit, s),
            Skill::Minions(s) => self.resolve_erxiang_minions_skill(actor, kit, s),
        }
    }
}
