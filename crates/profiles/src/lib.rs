#![forbid(unsafe_code)]

mod catalog;
mod dpr;
mod loadout;
mod panel;
mod signature_cones;
mod store;
mod training;

pub use catalog::{
    Affix, Catalog, Character, CharacterVariant, Eidolon, Growth, LightConeData, PropertyBonus,
    RelicData, RelicSet, RelicSlot, Requirement, Resource, Servant, ServantStat, Skill,
    SkillActivation, Superimposition, Trace,
};
pub use loadout::{FrozenCharacter, FrozenTeam, Loadout, RelicSubstatValues};
pub use panel::{CharacterStats, ScaledStat};
pub use signature_cones::signature_light_cone_id;
pub use star_rail_battle_core::{Config, LightCone, Relic, Relics};
pub use store::{
    AccountImportSummary, AccountInventory, Archive, ImportedLightCone, ImportedRelic,
    InventoryLightCone, InventoryRelic, LightConeEquipment, Profile, RelicImportSummary,
    RelicRolls, RelicSource, SavedTeam, Team, TeamSlots,
};
pub use training::training_catalog;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("invalid {field}: {detail}")]
    Invalid { field: &'static str, detail: String },
    #[error("{kind} not found: {id}")]
    NotFound { kind: &'static str, id: String },
    #[error("unsupported {kind} version: {version}")]
    Version { kind: &'static str, version: String },
    #[error("database operation failed: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("cannot prepare the fixture battle: {0}")]
    Battle(#[from] star_rail_battle_core::BattleError),
}

impl Error {
    fn invalid(field: &'static str, detail: impl Into<String>) -> Self {
        Self::Invalid {
            field,
            detail: detail.into(),
        }
    }

    fn missing(kind: &'static str, id: impl Into<String>) -> Self {
        Self::NotFound {
            kind,
            id: id.into(),
        }
    }
}

fn valid_id(id: &str) -> bool {
    id.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && id.split('.').all(|part| {
            part.as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphanumeric)
                && part.bytes().all(|c| {
                    c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'_')
                })
        })
}
