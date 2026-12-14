//! Synthetic and boss-part summon builders and AI dispatch.
//! Routes summon construction to region submodules and falls back to catalog enemies.

mod amphoreus;
mod as_a;
mod as_amphoreus;
mod as_b;
mod as_penacony;
mod classic_a;
mod classic_b;
mod erxiang;
pub(super) mod select;

use crate::{BattleError, OfficialEnemy, fixture::Stats};

use super::{OfficialEnemyKit, build_official_enemy};

pub(in crate::battle) fn build_official_enemy_summon(
    enemy: &OfficialEnemy,
) -> Result<(OfficialEnemyKit, Stats), BattleError> {
    if let Some(built) = classic_a::try_build(enemy)? {
        return Ok(built);
    }
    if let Some(built) = classic_b::try_build(enemy)? {
        return Ok(built);
    }
    if let Some(built) = amphoreus::try_build(enemy)? {
        return Ok(built);
    }
    if let Some(built) = erxiang::try_build(enemy)? {
        return Ok(built);
    }
    if let Some(built) = as_a::try_build(enemy)? {
        return Ok(built);
    }
    if let Some(built) = as_b::try_build(enemy)? {
        return Ok(built);
    }
    if let Some(built) = as_penacony::try_build(enemy)? {
        return Ok(built);
    }
    if let Some(built) = as_amphoreus::try_build(enemy)? {
        return Ok(built);
    }
    build_official_enemy(enemy)
}
