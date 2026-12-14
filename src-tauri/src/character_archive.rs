use std::{
    collections::BTreeMap,
    fs, io,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use star_rail_battle_core::{
    BattleError, DprResult, DprScenario, PreparedBattle, STANDARD_DPR_SCENARIO, calculate_dpr,
};
use star_rail_profiles::{
    AccountImportSummary, Archive, Catalog, CharacterStats, Eidolon, InventoryLightCone,
    InventoryRelic, LightCone, LightConeEquipment, Relic, RelicImportSummary, RelicSlot, SavedTeam,
    TeamSlots,
};

use crate::desktop_relic_export::{ExportError, account::AccountSnapshot, inventory_snapshot};

const MAX_CATALOG_BYTES: usize = 8 * 1024 * 1024;
const CATALOG_FILE: &str = "catalog.json";
const PROFILES_FILE: &str = "profiles.sqlite";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("no installed data pack")]
    MissingCatalog,
    #[error("invalid data pack: {0}")]
    Catalog(#[source] star_rail_profiles::Error),
    #[error("data pack exceeds its size limit")]
    CatalogSize,
    #[error("character archive: {0}")]
    Profile(#[from] star_rail_profiles::Error),
    #[error("character archive filesystem: {0}")]
    Io(#[from] io::Error),
    #[error("invalid team name")]
    TeamName,
    #[error("account selection is unavailable or has changed")]
    AccountSelection,
    #[error("invalid account remark")]
    AccountRemark,
    #[error("account snapshot is missing its game UID")]
    AccountUidMissing,
    #[error("account preferences: {0}")]
    AccountStorage(#[from] rusqlite::Error),
    #[error("fixed DPR: {0}")]
    Dpr(#[from] BattleError),
    #[error(transparent)]
    RelicSnapshot(#[from] ExportError),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterEdit {
    pub eidolon: u8,
    pub affinitive_eidolon: bool,
    pub light_cone: Option<LightConeEquipment>,
    pub relics: BTreeMap<RelicSlot, u32>,
}

#[derive(Serialize)]
pub struct CharacterSummary {
    id: String,
    name: String,
    rarity: u8,
    path: String,
    element: String,
    source_ids: Vec<String>,
    stats: CharacterStats,
}

#[derive(Serialize)]
pub struct RelicSummary {
    id: String,
    name: String,
    slot: RelicSlot,
    rarity: u8,
    max_level: u16,
    set_id: String,
    main_stats: Vec<String>,
}

#[derive(Serialize)]
pub struct SetSummary {
    name: String,
    effects: BTreeMap<u8, String>,
}

#[derive(Serialize)]
struct LightConeSummary {
    name: String,
    path: String,
    rarity: u8,
    default: LightCone,
}

#[derive(Serialize)]
pub struct Index {
    game_version: String,
    teams: Vec<SavedTeam>,
    pub characters: Vec<CharacterSummary>,
    light_cones: Vec<LightConeSummary>,
    relics: Vec<RelicSummary>,
    sets: BTreeMap<String, SetSummary>,
    properties: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct RelicOptions {
    main_stats: BTreeMap<String, f64>,
    pub substats: BTreeMap<String, Vec<u32>>,
    min_lines: u16,
    max_lines: u16,
}

#[derive(Serialize)]
pub struct CharacterProfile {
    level: u16,
    eidolons: [Eidolon; 6],
    special_eidolon: Option<Eidolon>,
    pub edit: CharacterEdit,
    pub stats: CharacterStats,
    trace_bonuses: BTreeMap<String, f64>,
}

pub struct CharacterArchive(Archive);

pub struct ResolvedOfficialTeam {
    pub characters: Vec<star_rail_battle_core::OfficialCharacter>,
    pub equipment: Vec<star_rail_battle_core::OfficialEquipment>,
    pub unsupported_characters: Vec<String>,
    pub names: Vec<crate::workbench::Name>,
}

#[derive(Serialize)]
pub struct TeamDprScenarioResult {
    pub id: &'static str,
    pub label: &'static str,
    pub target_count: usize,
    pub toughness: Vec<u16>,
    pub result: DprResult,
}

#[derive(Serialize)]
pub struct TeamDprReadiness {
    pub seed: u32,
    pub scenario: DprScenario,
    pub unsupported_characters: Vec<String>,
    pub result: Option<DprResult>,
    pub scenarios: Vec<TeamDprScenarioResult>,
}

pub(crate) fn run_dpr_scenarios(
    characters: &[star_rail_battle_core::OfficialCharacter],
    equipment: &[star_rail_battle_core::OfficialEquipment],
    seed: u32,
) -> Result<Vec<TeamDprScenarioResult>, Error> {
    let scenario = STANDARD_DPR_SCENARIO;
    let plan = PreparedBattle::official_dpr_with_equipment(characters, equipment, seed, 3)?;
    let single = calculate_dpr(&plan, &[120], scenario.cycles)?;
    let three = calculate_dpr(&plan, &scenario.toughness, scenario.cycles)?;
    let five = calculate_dpr(&plan, &[30, 30, 120, 30, 30], scenario.cycles)?;
    Ok(vec![
        TeamDprScenarioResult {
            id: "single",
            label: "单目标",
            target_count: 1,
            toughness: vec![120],
            result: single,
        },
        TeamDprScenarioResult {
            id: "three",
            label: "3目标",
            target_count: 3,
            toughness: scenario.toughness.to_vec(),
            result: three,
        },
        TeamDprScenarioResult {
            id: "five",
            label: "5目标",
            target_count: 5,
            toughness: vec![30, 30, 120, 30, 30],
            result: five,
        },
    ])
}

pub(crate) fn next_dpr_seed() -> u32 {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos() as u64)
        .unwrap_or(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut mixed = nanos ^ seq.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((mixed ^ (mixed >> 31)) as u32).max(1)
}

impl CharacterArchive {
    #[cfg(test)]
    pub fn installed(path: &Path) -> Result<Self, Error> {
        Self::installed_at(path, path)
    }

    pub fn installed_at(path: &Path, catalog_directory: &Path) -> Result<Self, Error> {
        let file = catalog_directory.join(CATALOG_FILE);
        match read_catalog(&file) {
            Ok(catalog) => Self::open(path, catalog),
            Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
                Self::open(path, default_catalog()?)
            }
            Err(error) => Err(error),
        }
    }

    pub fn import_catalog(
        path: &Path,
        catalog_directory: &Path,
        json: &str,
    ) -> Result<Self, Error> {
        let catalog = parse_catalog(json)?;
        let archive = Self::open(path, catalog)?;
        let staged = catalog_directory.join(format!("catalog.{}.tmp", std::process::id()));
        fs::write(&staged, json)?;
        fs::rename(staged, catalog_directory.join(CATALOG_FILE))?;
        Ok(archive)
    }

    pub fn open(path: &Path, catalog: Catalog) -> Result<Self, Error> {
        fs::create_dir_all(path)?;
        Ok(Self(Archive::open(path.join(PROFILES_FILE), catalog)?))
    }

    pub fn stored_account_uid(path: &Path) -> Result<Option<u32>, Error> {
        let database = path.join(PROFILES_FILE);
        if database.try_exists()? {
            Ok(Archive::stored_account_uid(&database)?)
        } else {
            Ok(None)
        }
    }

    pub(crate) fn archive(&self) -> &Archive {
        &self.0
    }

    #[cfg(test)]
    pub fn dpr_readiness(&self, team_id: &str) -> Result<TeamDprReadiness, Error> {
        self.dpr_readiness_with_seed(team_id, 42)
    }

    pub fn dpr_readiness_with_seed(
        &self,
        team_id: &str,
        seed: u32,
    ) -> Result<TeamDprReadiness, Error> {
        let resolved = self.official_team(team_id)?;
        let scenario = STANDARD_DPR_SCENARIO;
        let (result, scenarios) = if resolved.unsupported_characters.is_empty() {
            let scenarios = run_dpr_scenarios(&resolved.characters, &resolved.equipment, seed)?;
            let three = scenarios
                .iter()
                .find(|entry| entry.id == "three")
                .map(|entry| entry.result.clone());
            (three, scenarios)
        } else {
            (None, Vec::new())
        };
        Ok(TeamDprReadiness {
            seed,
            scenario,
            unsupported_characters: resolved.unsupported_characters,
            result,
            scenarios,
        })
    }

    pub fn official_team(&self, team_id: &str) -> Result<ResolvedOfficialTeam, Error> {
        let team = self.0.freeze_team(team_id)?;
        let catalog = self.0.catalog();
        let mut characters = Vec::with_capacity(team.members.len());
        let mut equipment = Vec::with_capacity(team.members.len());
        let mut unsupported_characters = Vec::new();
        let mut names = Vec::with_capacity(team.members.len());
        for member in &team.members {
            let entry = catalog.character(&member.character_form_id)?;
            match catalog.dpr_character(member)? {
                Some(character) => {
                    names.push(crate::workbench::Name {
                        id: character.unit_id.clone(),
                        name: entry.name.clone(),
                        character_id: Some(member.character_form_id.clone()),
                    });
                    characters.push(character);
                    equipment.push(catalog.dpr_equipment(member)?);
                }
                None => unsupported_characters.push(entry.name.clone()),
            }
        }
        Ok(ResolvedOfficialTeam {
            characters,
            equipment,
            unsupported_characters,
            names,
        })
    }

    pub fn index(&self) -> Result<Index, Error> {
        let catalog = self.0.catalog();
        Ok(Index {
            game_version: catalog.game_version.clone(),
            teams: self.0.saved_teams()?,
            characters: self.roster()?,
            light_cones: catalog
                .light_cones
                .iter()
                .map(|(id, cone)| {
                    Ok(LightConeSummary {
                        name: cone.name.clone(),
                        path: cone.path.clone(),
                        rarity: cone.rarity,
                        default: catalog.default_light_cone(id)?,
                    })
                })
                .collect::<Result<_, star_rail_profiles::Error>>()?,
            relics: catalog
                .relics
                .iter()
                .map(|(id, relic)| RelicSummary {
                    id: id.clone(),
                    name: relic.name.clone(),
                    slot: relic.slot,
                    rarity: relic.rarity,
                    max_level: relic.max_level,
                    set_id: relic.set_id.clone(),
                    main_stats: catalog.main_affixes[&relic.main_group]
                        .keys()
                        .cloned()
                        .collect(),
                })
                .collect(),
            sets: catalog
                .relic_sets
                .iter()
                .map(|(id, set)| {
                    (
                        id.clone(),
                        SetSummary {
                            name: set.name.clone(),
                            effects: set.effects.clone(),
                        },
                    )
                })
                .collect(),
            properties: catalog.properties.clone(),
        })
    }

    pub fn roster(&self) -> Result<Vec<CharacterSummary>, Error> {
        let catalog = self.0.catalog();
        let saved = self.0.active_loadouts()?;
        catalog
            .characters
            .iter()
            .map(|(id, character)| {
                let stats = match saved.get(id) {
                    Some(loadout) => catalog.character_stats(id, loadout)?,
                    None => catalog.character_stats(id, &catalog.default_loadout(id)?)?,
                };
                Ok(CharacterSummary {
                    id: id.clone(),
                    name: character.name.clone(),
                    rarity: character.rarity,
                    path: character.path.clone(),
                    element: character.element.clone(),
                    source_ids: character.source_ids.clone(),
                    stats,
                })
            })
            .collect()
    }

    pub fn relic_options(&self, id: &str, level: u16) -> Result<RelicOptions, Error> {
        let catalog = self.0.catalog();
        let substats = catalog.relic_substat_values(id, level)?;
        let main_stats = catalog.main_affixes[&catalog.relics[id].main_group]
            .keys()
            .map(|property| {
                Ok((
                    property.clone(),
                    catalog.relic_main_value(id, property, level)?,
                ))
            })
            .collect::<Result<_, star_rail_profiles::Error>>()?;
        Ok(RelicOptions {
            main_stats,
            substats: substats.values,
            min_lines: substats.min_lines,
            max_lines: substats.max_lines,
        })
    }

    pub fn profile(&mut self, id: &str) -> Result<CharacterProfile, Error> {
        let stored = self.0.ensure_profile(id)?;
        let catalog = self.0.catalog();
        let character = catalog.character(id)?;
        let active = &stored.presets[&stored.current_preset];
        Ok(CharacterProfile {
            level: active.config.level,
            eidolons: character.variants[&active.variant_id].eidolons.clone(),
            special_eidolon: character.affinitive_eidolon.clone(),
            stats: catalog.character_stats(id, active)?,
            trace_bonuses: catalog
                .trace_bonuses(id, active)?
                .into_iter()
                .map(|(property, value)| (property.to_owned(), value))
                .collect(),
            edit: CharacterEdit {
                eidolon: active.config.eidolon,
                affinitive_eidolon: active.affinitive_eidolon,
                light_cone: self
                    .0
                    .equipped_light_cone_id(id)?
                    .map(LightConeEquipment::Inventory)
                    .or_else(|| {
                        active
                            .config
                            .light_cone
                            .clone()
                            .map(LightConeEquipment::Custom)
                    }),
                relics: self.0.equipped_relic_ids(id)?,
            },
        })
    }

    pub fn save(&mut self, id: &str, edit: CharacterEdit) -> Result<CharacterProfile, Error> {
        self.0.save_character_equipment(
            id,
            edit.eidolon,
            edit.affinitive_eidolon,
            edit.light_cone,
            &edit.relics,
        )?;
        self.profile(id)
    }

    pub fn inventory(&self) -> Result<Vec<InventoryRelic>, Error> {
        Ok(self.0.inventory()?)
    }

    pub fn import_relics(&mut self, snapshot: &str) -> Result<RelicImportSummary, Error> {
        let relics = inventory_snapshot(snapshot, self.0.catalog())?;
        Ok(self.0.import_inventory_relics(&relics)?)
    }

    #[cfg(test)]
    pub fn import_account(
        &mut self,
        snapshot: &str,
        origin: crate::desktop_relic_export::ExportOrigin,
    ) -> Result<AccountImportSummary, Error> {
        self.apply_snapshot(AccountSnapshot::parse(snapshot, origin)?)
    }

    pub fn apply_snapshot(
        &mut self,
        snapshot: AccountSnapshot,
    ) -> Result<AccountImportSummary, Error> {
        let inventory = snapshot.inventory(self.0.catalog())?;
        Ok(self.0.import_account(&inventory)?)
    }

    pub fn light_cone_inventory(&self) -> Result<Vec<InventoryLightCone>, Error> {
        Ok(self.0.light_cone_inventory()?)
    }

    pub fn save_light_cone(
        &mut self,
        id: Option<u32>,
        cone: &LightCone,
    ) -> Result<Vec<InventoryLightCone>, Error> {
        self.0.save_inventory_light_cone(id, cone)?;
        self.light_cone_inventory()
    }

    pub fn delete_light_cone(&mut self, id: u32) -> Result<Vec<InventoryLightCone>, Error> {
        self.0.delete_inventory_light_cone(id)?;
        self.light_cone_inventory()
    }

    pub fn save_relic(
        &mut self,
        id: Option<u32>,
        relic: &Relic,
    ) -> Result<Vec<InventoryRelic>, Error> {
        self.0.save_inventory_relic(id, relic)?;
        self.inventory()
    }

    pub fn delete_relic(&mut self, id: u32) -> Result<Vec<InventoryRelic>, Error> {
        self.0.delete_inventory_relic(id)?;
        self.inventory()
    }

    pub fn save_team(
        &mut self,
        id: Option<&str>,
        name: &str,
        slots: &TeamSlots,
    ) -> Result<SavedTeam, Error> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 48 || name.chars().any(char::is_control) {
            return Err(Error::TeamName);
        }
        Ok(self.0.save_named_team(id, name, slots)?)
    }
}

#[cfg(debug_assertions)]
fn default_catalog() -> Result<Catalog, Error> {
    let generated = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.m03-data/4.7.0/catalog.json");
    match read_catalog(&generated) {
        Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
            Err(Error::MissingCatalog)
        }
        result => result,
    }
}

#[cfg(not(debug_assertions))]
fn default_catalog() -> Result<Catalog, Error> {
    #[cfg(bundled_catalog)]
    let json = Some(include_str!("../../.m03-data/4.7.0/catalog.json"));
    #[cfg(not(bundled_catalog))]
    let json = None;

    parse_catalog(json.ok_or(Error::MissingCatalog)?)
}

fn read_catalog(path: &Path) -> Result<Catalog, Error> {
    if fs::metadata(path)?.len() > MAX_CATALOG_BYTES as u64 {
        return Err(Error::CatalogSize);
    }
    parse_catalog(&fs::read_to_string(path)?)
}

fn parse_catalog(json: &str) -> Result<Catalog, Error> {
    if json.len() > MAX_CATALOG_BYTES {
        return Err(Error::CatalogSize);
    }
    Catalog::from_json(json).map_err(Error::Catalog)
}
