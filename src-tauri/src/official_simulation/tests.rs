//! Tests for official battle simulation session setup and endgame preset waves.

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
        buff_ids: vec![3_110_018, 3_111_094],
    };
    let waves = resolve_enemy_source(dir.path(), &source).unwrap();
    assert_eq!(waves.len(), 2);
    assert_eq!(waves[0][0].unit_id, "enemy.w1.slot1");
    assert_eq!(waves[1][0].unit_id, "enemy.w2.slot1");
    let readiness = check_encounter_waves(&archive, &saved.id, &waves).unwrap();
    assert!(readiness.ready);
    let mut store = SessionStore::default();
    let view = start_encounter_waves(
        &mut store,
        &archive,
        &saved.id,
        &waves,
        1,
        true,
        source.stage_buff_ids(),
    )
    .unwrap();
    let wave1_enemy = view
        .snapshot
        .units
        .iter()
        .find(|u| u.unit_id == "enemy.w1.slot1")
        .unwrap();
    assert_eq!(wave1_enemy.max_hp, 356_804);
}
