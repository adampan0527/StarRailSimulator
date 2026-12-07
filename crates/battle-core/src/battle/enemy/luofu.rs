//! Xianzhou Luofu enemy region dispatcher (Bosses, Aurumaton, Abundance, Borisin).
//! Dispatches kit construction, AI selection, and skill resolution to family submodules.

pub(in crate::battle) mod abundance;
pub(in crate::battle) mod aurumaton;
pub(in crate::battle) mod borisin;
pub(in crate::battle) mod bosses;

use crate::{BattleError, battle::Battle};

use super::{
    EnemyTurnFlow, OfficialEnemyKit,
    catalog::RawEnemy,
    kit::EliteKitSpec,
    runtime::{EnemyRuntimeState, EnemySelectContext},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Ai {
    Boss(bosses::Ai),
    Aurumaton(aurumaton::Ai),
    Abundance(abundance::Ai),
    Borisin(borisin::Ai),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum Skill {
    Boss(bosses::Skill),
    Aurumaton(aurumaton::Skill),
    Abundance(abundance::Skill),
    Borisin(borisin::Skill),
}

pub(super) fn build_kit(raw: &RawEnemy) -> Result<Option<EliteKitSpec>, BattleError> {
    if let Some(spec) = bosses::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = aurumaton::build_kit(raw)? {
        return Ok(Some(spec));
    }
    if let Some(spec) = abundance::build_kit(raw)? {
        return Ok(Some(spec));
    }
    borisin::build_kit(raw)
}

pub(super) fn select_skill(
    ai: Ai,
    state: &mut EnemyRuntimeState,
    ctx: EnemySelectContext,
) -> Option<usize> {
    match ai {
        Ai::Boss(kind) => bosses::select_skill(kind, state, ctx),
        Ai::Aurumaton(kind) => aurumaton::select_skill(kind, state, ctx),
        Ai::Abundance(kind) => abundance::select_skill(kind, state, ctx),
        Ai::Borisin(kind) => borisin::select_skill(kind, state, ctx),
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn resolve_luofu_skill(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::Boss(s) => self.resolve_luofu_boss_skill(actor, s),
            Skill::Aurumaton(s) => self.resolve_aurumaton_skill(actor, s),
            Skill::Abundance(s) => self.resolve_abundance_skill(actor, s),
            Skill::Borisin(s) => self.resolve_borisin_skill(actor, kit, s),
        }
    }
}
