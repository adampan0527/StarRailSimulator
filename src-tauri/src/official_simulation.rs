use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use star_rail_battle_core::{
    ActionOrderEntry, Battle, BattleError, Command, EnemyStatOverride, Event, LogMode,
    OfficialEnemy, PreparedBattle, Snapshot, supports_official_enemy,
};
use tauri::{AppHandle, Manager};

use crate::character_archive::{CharacterArchive, Error as ArchiveError};
use crate::desktop_characters::with_active_archive_blocking;
use crate::enemy_formations::{EnemyFormation, enemy_display_name, load_formation};
use crate::workbench::Name;

#[derive(Default)]
pub(crate) struct OfficialSimulationState(Mutex<SessionStore>);

#[derive(Default)]
struct SessionStore {
    next_id: u32,
    active: Option<ActiveSession>,
}

struct ActiveSession {
    id: u32,
    seed: u32,
    plan: PreparedBattle,
    commands: Vec<Command>,
    names: Vec<Name>,
}

#[derive(Debug, Serialize)]
pub(crate) struct EncounterReadiness {
    pub ready: bool,
    pub unsupported_allies: Vec<String>,
    pub unsupported_enemies: Vec<String>,
    pub empty_ally_team: bool,
    pub empty_enemy_formation: bool,
}

#[derive(Serialize)]
pub(crate) struct OfficialBattleView {
    pub id: u32,
    pub seed: u32,
    pub can_undo: bool,
    pub snapshot: Snapshot,
    pub order: Vec<ActionOrderEntry>,
    pub legal_actions: Vec<Command>,
    pub events: Vec<Event>,
    pub names: Vec<Name>,
}

#[derive(Debug, Serialize)]
pub(crate) struct CommandError {
    pub code: &'static str,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum EnemySource {
    Custom { formation_id: u32 },
    Preset { waves: Vec<Vec<PresetEnemySlot>> },
}

#[derive(Clone, Debug, Deserialize)]
pub(crate) struct PresetEnemySlot {
    pub enemy_id: String,
    pub name: Option<String>,
    pub level: u16,
    pub hp: Option<u32>,
    pub attack: Option<u32>,
    pub defense: Option<u32>,
}

#[derive(Clone, Debug)]
pub(crate) struct ResolvedEnemySlot {
    pub unit_id: String,
    pub enemy_id: String,
    pub display_name: Option<String>,
    pub level: u16,
    pub hp: Option<u32>,
    pub attack: Option<u32>,
    pub defense: Option<u32>,
}

pub(crate) fn waves_from_formation(formation: &EnemyFormation) -> Vec<Vec<ResolvedEnemySlot>> {
    let wave: Vec<ResolvedEnemySlot> = formation
        .slots
        .iter()
        .enumerate()
        .filter_map(|(pos, slot)| {
            slot.as_ref().map(|entry| ResolvedEnemySlot {
                unit_id: format!("enemy.slot{}", pos + 1),
                enemy_id: entry.enemy_id.clone(),
                display_name: None,
                level: u16::from(entry.level),
                hp: None,
                attack: None,
                defense: None,
            })
        })
        .collect();
    if wave.is_empty() {
        Vec::new()
    } else {
        vec![wave]
    }
}

pub(crate) fn resolve_enemy_source(
    data_dir: &Path,
    source: &EnemySource,
) -> Result<Vec<Vec<ResolvedEnemySlot>>, CommandError> {
    match source {
        EnemySource::Custom { formation_id } => {
            let formation = load_formation(data_dir, *formation_id)
                .map_err(|code| CommandError { code })?
                .ok_or(CommandError {
                    code: "enemy_formation_missing",
                })?;
            Ok(waves_from_formation(&formation))
        }
        EnemySource::Preset { waves } => {
            let single_wave = waves.len() <= 1;
            let mut resolved = Vec::with_capacity(waves.len());
            for (wave_idx, wave) in waves.iter().enumerate() {
                if wave.is_empty() {
                    continue;
                }
                let mut entries = Vec::with_capacity(wave.len());
                for (pos, slot) in wave.iter().enumerate() {
                    let unit_id = if single_wave {
                        format!("enemy.slot{}", pos + 1)
                    } else {
                        format!("enemy.w{}.slot{}", wave_idx + 1, pos + 1)
                    };
                    entries.push(ResolvedEnemySlot {
                        unit_id,
                        enemy_id: slot.enemy_id.clone(),
                        display_name: slot.name.clone(),
                        level: slot.level,
                        hp: slot.hp,
                        attack: slot.attack,
                        defense: slot.defense,
                    });
                }
                resolved.push(entries);
            }
            Ok(resolved)
        }
    }
}

pub(crate) fn map_battle_error(error: &BattleError) -> &'static str {
    match error {
        BattleError::StaleDecision => "stale_decision",
        BattleError::BattleEnded => "battle_ended",
        BattleError::InsufficientSkillPoints => "insufficient_skill_points",
        BattleError::InsufficientEnergy | BattleError::InsufficientUltimateResource => {
            "insufficient_energy"
        }
        BattleError::IllegalTiming | BattleError::InvalidActor => "illegal_timing",
        BattleError::InvalidTarget => "invalid_target",
        BattleError::UnsupportedData(_) => "unsupported_encounter",
        BattleError::UnsupportedSchema(_) | BattleError::UnsupportedVersion { .. } => {
            "incompatible_version"
        }
        BattleError::InvalidInput(_) | BattleError::InvalidJson(_) => "invalid_encounter",
    }
}

#[cfg_attr(not(test), allow(dead_code))]
fn check_encounter(
    archive: &CharacterArchive,
    team_id: &str,
    formation: &EnemyFormation,
) -> Result<EncounterReadiness, ArchiveError> {
    check_encounter_waves(archive, team_id, &waves_from_formation(formation))
}

fn check_encounter_waves(
    archive: &CharacterArchive,
    team_id: &str,
    waves: &[Vec<ResolvedEnemySlot>],
) -> Result<EncounterReadiness, ArchiveError> {
    let resolved = archive.official_team(team_id)?;
    let mut unsupported_enemies = Vec::new();
    let mut enemy_count = 0_usize;
    for slot in waves.iter().flat_map(|wave| wave.iter()) {
        enemy_count += 1;
        if !supports_official_enemy(&slot.enemy_id) {
            let name = slot
                .display_name
                .clone()
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| enemy_display_name(&slot.enemy_id));
            if !unsupported_enemies.contains(&name) {
                unsupported_enemies.push(name);
            }
        }
    }
    let empty_ally_team =
        resolved.characters.is_empty() && resolved.unsupported_characters.is_empty();
    let empty_enemy_formation = enemy_count == 0;
    let ready = !empty_ally_team
        && !empty_enemy_formation
        && resolved.unsupported_characters.is_empty()
        && unsupported_enemies.is_empty();
    Ok(EncounterReadiness {
        ready,
        unsupported_allies: resolved.unsupported_characters,
        unsupported_enemies,
        empty_ally_team,
        empty_enemy_formation,
    })
}

fn build_names(
    ally_names: Vec<Name>,
    waves: &[Vec<ResolvedEnemySlot>],
    plan: &PreparedBattle,
) -> Vec<Name> {
    let mut names = ally_names;
    let occupied: Vec<&ResolvedEnemySlot> = waves.iter().flat_map(|wave| wave.iter()).collect();
    let mut counts = std::collections::BTreeMap::<&str, usize>::new();
    for slot in &occupied {
        *counts.entry(slot.enemy_id.as_str()).or_insert(0) += 1;
    }
    let mut seen = std::collections::BTreeMap::<&str, usize>::new();
    for slot in &occupied {
        let base = slot
            .display_name
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| enemy_display_name(&slot.enemy_id));
        let label = if counts.get(slot.enemy_id.as_str()).copied().unwrap_or(0) > 1 {
            let index = seen.entry(slot.enemy_id.as_str()).or_insert(0);
            *index += 1;
            format!("{base} #{index}")
        } else {
            base
        };
        names.push(Name {
            id: slot.unit_id.clone(),
            name: label,
            character_id: None,
        });
        if slot.enemy_id == "1003010" {
            for idx in 1..=4 {
                names.push(Name {
                    id: format!("{}:summon:{idx}", slot.unit_id),
                    name: format!("银鬃近卫（召唤 #{idx}）"),
                    character_id: None,
                });
            }
        }
    }
    for (unit_id, catalog_enemy_id) in plan.enemy_unit_catalog_ids() {
        if !names.iter().any(|entry| entry.id == unit_id) {
            let resolved_label = catalog_enemy_id
                .map(enemy_display_name)
                .filter(|label| Some(label.as_str()) != catalog_enemy_id);
            let label = resolved_label.unwrap_or_else(|| {
                unit_id
                    .split_once(':')
                    .and_then(|(owner_id, _)| names.iter().find(|entry| entry.id == owner_id))
                    .map_or_else(
                        || unit_id.to_owned(),
                        |owner| format!("{}·召唤物", owner.name),
                    )
            });
            names.push(Name {
                id: unit_id.to_owned(),
                name: label,
                character_id: None,
            });
        }
    }
    names
}

fn view_from_battle(session: &ActiveSession, battle: &Battle<'_>) -> OfficialBattleView {
    OfficialBattleView {
        id: session.id,
        seed: session.seed,
        can_undo: !session.commands.is_empty(),
        snapshot: battle.snapshot(),
        order: battle.action_order(),
        legal_actions: battle.legal_actions(),
        events: battle.events().to_vec(),
        names: session
            .names
            .iter()
            .map(|entry| Name {
                id: entry.id.clone(),
                name: entry.name.clone(),
                character_id: entry.character_id.clone(),
            })
            .collect(),
    }
}

pub(crate) fn prepare_encounter_waves(
    archive: &CharacterArchive,
    team_id: &str,
    waves: &[Vec<ResolvedEnemySlot>],
    seed: u32,
    enable_techniques: bool,
) -> Result<(PreparedBattle, Vec<Name>), CommandError> {
    let resolved = archive.official_team(team_id).map_err(|_| CommandError {
        code: "invalid_team",
    })?;
    if resolved.characters.is_empty() || !resolved.unsupported_characters.is_empty() {
        return Err(CommandError {
            code: "unsupported_encounter",
        });
    }
    let battle_waves: Vec<Vec<OfficialEnemy>> = waves
        .iter()
        .filter(|wave| !wave.is_empty())
        .map(|wave| {
            wave.iter()
                .map(|slot| OfficialEnemy {
                    unit_id: slot.unit_id.clone(),
                    enemy_id: slot.enemy_id.clone(),
                    level: slot.level,
                })
                .collect()
        })
        .collect();
    if battle_waves.is_empty() {
        return Err(CommandError {
            code: "invalid_enemy_formation",
        });
    }
    let mut plan = PreparedBattle::official_encounter_with_equipment(
        &resolved.characters,
        &resolved.equipment,
        &battle_waves,
        seed,
        3,
    )
    .map_err(|error| CommandError {
        code: map_battle_error(&error),
    })?;
    let overrides: Vec<EnemyStatOverride> = waves
        .iter()
        .flat_map(|wave| wave.iter())
        .filter(|slot| slot.hp.is_some() || slot.attack.is_some() || slot.defense.is_some())
        .map(|slot| EnemyStatOverride {
            unit_id: slot.unit_id.clone(),
            hp: slot.hp,
            attack: slot.attack,
            defense: slot.defense,
        })
        .collect();
    if !overrides.is_empty() {
        plan.apply_enemy_stat_overrides(&overrides);
    }
    if enable_techniques {
        plan.enable_endgame_techniques();
    }
    let names = build_names(resolved.names, waves, &plan);
    Ok((plan, names))
}

#[cfg_attr(not(test), allow(dead_code))]
fn start_encounter(
    store: &mut SessionStore,
    archive: &CharacterArchive,
    team_id: &str,
    formation: &EnemyFormation,
    seed: u32,
) -> Result<OfficialBattleView, CommandError> {
    start_encounter_waves(
        store,
        archive,
        team_id,
        &waves_from_formation(formation),
        seed,
        false,
    )
}

fn start_encounter_waves(
    store: &mut SessionStore,
    archive: &CharacterArchive,
    team_id: &str,
    waves: &[Vec<ResolvedEnemySlot>],
    seed: u32,
    enable_techniques: bool,
) -> Result<OfficialBattleView, CommandError> {
    let (plan, names) = prepare_encounter_waves(archive, team_id, waves, seed, enable_techniques)?;
    store.next_id = store.next_id.saturating_add(1).max(1);
    let session = ActiveSession {
        id: store.next_id,
        seed,
        plan,
        commands: Vec::new(),
        names,
    };
    let view = {
        let battle = Battle::start(&session.plan, LogMode::Detailed);
        view_from_battle(&session, &battle)
    };
    store.active = Some(session);
    Ok(view)
}

fn apply_encounter_command(
    store: &mut SessionStore,
    session_id: u32,
    command: Command,
) -> Result<OfficialBattleView, CommandError> {
    let session = store
        .active
        .as_mut()
        .filter(|active| active.id == session_id)
        .ok_or(CommandError {
            code: "session_not_found",
        })?;
    let mut battle =
        Battle::replay(&session.plan, &session.commands, LogMode::Detailed).map_err(|error| {
            CommandError {
                code: map_battle_error(&error),
            }
        })?;
    battle.apply(&command).map_err(|error| CommandError {
        code: map_battle_error(&error),
    })?;
    session.commands.push(command);
    Ok(view_from_battle(session, &battle))
}

fn undo_encounter_command(
    store: &mut SessionStore,
    session_id: u32,
) -> Result<OfficialBattleView, CommandError> {
    let session = store
        .active
        .as_mut()
        .filter(|active| active.id == session_id)
        .ok_or(CommandError {
            code: "session_not_found",
        })?;
    session.commands.pop();
    let battle =
        Battle::replay(&session.plan, &session.commands, LogMode::Detailed).map_err(|error| {
            CommandError {
                code: map_battle_error(&error),
            }
        })?;
    Ok(view_from_battle(session, &battle))
}

#[tauri::command]
pub(crate) async fn official_battle_check(
    app: AppHandle,
    scope: Option<String>,
    team_id: String,
    enemy_source: EnemySource,
) -> Result<EncounterReadiness, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_dir = app.path().app_local_data_dir().map_err(|_| CommandError {
            code: "storage_failed",
        })?;
        let waves = resolve_enemy_source(&data_dir, &enemy_source)?;
        with_active_archive_blocking(&app, scope.as_deref(), |archive| {
            check_encounter_waves(archive, &team_id, &waves)
        })
        .map_err(|error| CommandError { code: error.code })
    })
    .await
    .map_err(|_| CommandError {
        code: "storage_failed",
    })?
}

#[tauri::command]
pub(crate) async fn official_battle_start(
    app: AppHandle,
    scope: Option<String>,
    team_id: String,
    enemy_source: EnemySource,
    seed: u32,
) -> Result<OfficialBattleView, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let data_dir = app.path().app_local_data_dir().map_err(|_| CommandError {
            code: "storage_failed",
        })?;
        let enable_techniques = matches!(enemy_source, EnemySource::Preset { .. });
        let waves = resolve_enemy_source(&data_dir, &enemy_source)?;
        let sim_state = app.state::<OfficialSimulationState>();
        let mut store = sim_state.0.lock().map_err(|_| CommandError {
            code: "storage_failed",
        })?;
        let mut result = Err(CommandError {
            code: "storage_failed",
        });
        with_active_archive_blocking(&app, scope.as_deref(), |archive| {
            result = start_encounter_waves(
                &mut store,
                archive,
                &team_id,
                &waves,
                seed,
                enable_techniques,
            );
            Ok(())
        })
        .map_err(|error| CommandError { code: error.code })?;
        result
    })
    .await
    .map_err(|_| CommandError {
        code: "storage_failed",
    })?
}

#[tauri::command]
pub(crate) async fn official_battle_command(
    app: AppHandle,
    session_id: u32,
    command: Command,
) -> Result<OfficialBattleView, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let sim_state = app.state::<OfficialSimulationState>();
        let mut store = sim_state.0.lock().map_err(|_| CommandError {
            code: "storage_failed",
        })?;
        apply_encounter_command(&mut store, session_id, command)
    })
    .await
    .map_err(|_| CommandError {
        code: "storage_failed",
    })?
}

#[tauri::command]
pub(crate) async fn official_battle_undo(
    app: AppHandle,
    session_id: u32,
) -> Result<OfficialBattleView, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let sim_state = app.state::<OfficialSimulationState>();
        let mut store = sim_state.0.lock().map_err(|_| CommandError {
            code: "storage_failed",
        })?;
        undo_encounter_command(&mut store, session_id)
    })
    .await
    .map_err(|_| CommandError {
        code: "storage_failed",
    })?
}

#[cfg(all(test, bundled_catalog))]
mod tests {
    use super::*;
    use crate::enemy_formations::Slot;
    use crate::workbench_tests::TestData;

    fn sample_archive() -> (TestData, CharacterArchive, String) {
        let dir = TestData::new();
        let mut archive = CharacterArchive::installed(dir.path()).unwrap();
        let saved = archive
            .save_team(
                None,
                "测试队",
                &[
                    Some("character.1008".into()),
                    Some("character.1013".into()),
                    None,
                    None,
                ],
            )
            .unwrap();
        (dir, archive, saved.id)
    }

    #[test]
    fn readiness_reports_unsupported_enemies_and_allows_verified_formations() {
        let (_dir, archive, team_id) = sample_archive();
        let unsupported = EnemyFormation {
            id: 1,
            name: "未接入首领".into(),
            slots: [
                Some(Slot {
                    enemy_id: "9999999".into(),
                    level: 80,
                }),
                None,
                None,
                None,
                None,
            ],
        };
        let report = check_encounter(&archive, &team_id, &unsupported).unwrap();
        assert!(!report.ready);
        assert_eq!(report.unsupported_enemies, vec!["敌人 9999999"]);

        let supported = EnemyFormation {
            id: 2,
            name: "银鬃尉官".into(),
            slots: [
                Some(Slot {
                    enemy_id: "1003010".into(),
                    level: 80,
                }),
                Some(Slot {
                    enemy_id: "8001010".into(),
                    level: 80,
                }),
                None,
                None,
                None,
            ],
        };
        let ready = check_encounter(&archive, &team_id, &supported).unwrap();
        assert!(ready.ready);
        assert!(ready.unsupported_allies.is_empty());
        assert!(ready.unsupported_enemies.is_empty());
    }

    #[test]
    fn official_battle_session_applies_commands_rejects_stale_and_supports_undo() {
        let (_dir, archive, team_id) = sample_archive();
        let formation = EnemyFormation {
            id: 1,
            name: "炎华造物".into(),
            slots: [
                Some(Slot {
                    enemy_id: "8001010".into(),
                    level: 80,
                }),
                None,
                None,
                None,
                None,
            ],
        };
        let mut store = SessionStore::default();
        let initial = start_encounter(&mut store, &archive, &team_id, &formation, 42).unwrap();
        assert!(!initial.can_undo);
        assert!(!initial.legal_actions.is_empty());
        let first_cmd = initial.legal_actions[0].clone();

        let after = apply_encounter_command(&mut store, initial.id, first_cmd.clone()).unwrap();
        assert!(after.can_undo);
        assert!(after.events.len() > initial.events.len());

        // Re-submitting the stale command is rejected cleanly without mutating state.
        let stale = apply_encounter_command(&mut store, initial.id, first_cmd);
        assert_eq!(stale.err().map(|e| e.code), Some("stale_decision"));

        // Undo restores the exact initial snapshot and event count.
        let undone = undo_encounter_command(&mut store, initial.id).unwrap();
        assert!(!undone.can_undo);
        assert_eq!(undone.snapshot, initial.snapshot);
        assert_eq!(undone.events.len(), initial.events.len());
    }

    #[test]
    fn silvermane_lieutenant_names_summons_and_session_stays_isolated_after_team_edit() {
        let (_dir, mut archive, team_id) = sample_archive();
        let formation = EnemyFormation {
            id: 3,
            name: "银鬃尉官测试".into(),
            slots: [
                Some(Slot {
                    enemy_id: "1003010".into(),
                    level: 80,
                }),
                None,
                None,
                None,
                None,
            ],
        };
        let mut store = SessionStore::default();
        let initial = start_encounter(&mut store, &archive, &team_id, &formation, 7).unwrap();
        assert!(
            initial
                .names
                .iter()
                .any(|n| n.id == "enemy.slot1" && n.name == "银鬃尉官")
        );
        assert!(
            initial
                .names
                .iter()
                .any(|n| n.id == "enemy.slot1:summon:1" && n.name == "银鬃近卫（召唤 #1）")
        );

        // Mutating the saved team afterward must not affect the frozen active session.
        archive
            .save_team(
                Some(&team_id),
                "修改后",
                &[Some("character.1004".into()), None, None, None],
            )
            .unwrap();
        let cmd = initial.legal_actions[0].clone();
        let next = apply_encounter_command(&mut store, initial.id, cmd).unwrap();
        assert!(next.can_undo);
        assert!(
            next.names
                .iter()
                .any(|n| n.character_id.as_deref() == Some("character.1008"))
        );
        assert!(
            !next
                .names
                .iter()
                .any(|n| n.character_id.as_deref() == Some("character.1004"))
        );
    }

    #[test]
    fn preset_waves_apply_endgame_hp_override() {
        let dir = TestData::new();
        let mut archive = CharacterArchive::installed(dir.path()).unwrap();
        let saved = archive
            .save_team(
                None,
                "深渊测试队",
                &[Some("character.1008".into()), None, None, None],
            )
            .unwrap();
        let source = EnemySource::Preset {
            waves: vec![
                vec![PresetEnemySlot {
                    enemy_id: "8013010".into(),
                    name: Some("虚卒•践踏者".into()),
                    level: 95,
                    hp: Some(356_804),
                    attack: Some(626),
                    defense: Some(1150),
                }],
                vec![PresetEnemySlot {
                    enemy_id: "8001010".into(),
                    name: Some("炎华造物".into()),
                    level: 95,
                    hp: Some(123_456),
                    attack: None,
                    defense: None,
                }],
            ],
        };
        let waves = resolve_enemy_source(dir.path(), &source).unwrap();
        assert_eq!(waves.len(), 2);
        assert_eq!(waves[0][0].unit_id, "enemy.w1.slot1");
        assert_eq!(waves[1][0].unit_id, "enemy.w2.slot1");
        let readiness = check_encounter_waves(&archive, &saved.id, &waves).unwrap();
        assert!(readiness.ready);
        let mut store = SessionStore::default();
        let view = start_encounter_waves(&mut store, &archive, &saved.id, &waves, 1, true).unwrap();
        let wave1_enemy = view
            .snapshot
            .units
            .iter()
            .find(|u| u.unit_id == "enemy.w1.slot1")
            .unwrap();
        assert_eq!(wave1_enemy.max_hp, 356_804);
    }
}
