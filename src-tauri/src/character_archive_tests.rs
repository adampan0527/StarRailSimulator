//! Character archive integration tests and module registry.

use star_rail_battle_core::Session;
use star_rail_profiles::{Archive, training_catalog};

use crate::{character_archive::CharacterArchive, workbench_tests::TestData};

const EXAMPLE: &str = include_str!("../../contracts/battle-session.v1.example.json");

#[cfg(bundled_catalog)]
mod archer;
mod archive_import;
#[cfg(bundled_catalog)]
mod ashveil;
#[cfg(bundled_catalog)]
mod aventurine_surf;
#[cfg(bundled_catalog)]
mod blade_recast;
#[cfg(bundled_catalog)]
mod dahlia;
#[cfg(bundled_catalog)]
mod evanescia;
#[cfg(bundled_catalog)]
mod gilgamesh;
#[cfg(bundled_catalog)]
mod himeko_departure;
#[cfg(bundled_catalog)]
mod pearl;
#[cfg(bundled_catalog)]
mod rin;
#[cfg(bundled_catalog)]
mod robin_sunny;
#[cfg(bundled_catalog)]
mod saber;
#[cfg(bundled_catalog)]
mod silver_wolf_999;
#[cfg(bundled_catalog)]
mod teams_a;
#[cfg(bundled_catalog)]
mod teams_b;
#[cfg(bundled_catalog)]
mod trailblazer_destruction;
#[cfg(bundled_catalog)]
mod trailblazer_elation;
#[cfg(bundled_catalog)]
mod trailblazer_preservation;

#[test]
fn dpr_checks_selected_saved_team_against_fixed_scenario() {
    let dir = TestData::new();
    let session = Session::from_json(EXAMPLE).unwrap();
    let mut archive = CharacterArchive::open(dir.path(), training_catalog(&session)).unwrap();
    let slots = [
        Some("dan_heng.hunt".into()),
        None,
        Some("march_7th.preservation".into()),
        None,
    ];
    let selected = archive.save_team(None, "固定靶场", &slots).unwrap();
    let empty = archive
        .save_team(None, "空白配队", &[None, None, None, None])
        .unwrap();

    let checked = archive.dpr_readiness(&selected.id).unwrap();
    assert_eq!(checked.scenario.cycles.get(), 3);
    assert_eq!(checked.scenario.toughness, [30, 120, 30]);
    assert!(checked.result.is_none());
    assert_eq!(
        checked.unsupported_characters,
        ["丹恒 · 巡猎", "三月七 · 存护"]
    );
    assert!(archive.dpr_readiness(&empty.id).is_err());
    assert!(archive.dpr_readiness("team.missing").is_err());
}

#[cfg(bundled_catalog)]
#[test]
fn official_saved_team_runs_fixed_dpr_with_resolved_loadouts() {
    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let arlan = "character.1008";
    let herta = "character.1013";
    let serval = "character.1103";
    let slots = [
        None,
        Some(arlan.into()),
        Some(herta.into()),
        Some(serval.into()),
    ];
    let saved = archive.save_team(None, "角色靶场", &slots).unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&saved.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let first = run();
    assert!(first.total_damage > 0);
    assert_eq!(
        first
            .characters
            .iter()
            .map(|entry| entry.unit_id.as_str())
            .collect::<Vec<_>>(),
        [arlan, herta, serval],
    );
    assert!(first.characters.iter().all(|entry| entry.own_damage > 0));
    assert_eq!(first.targets.len(), 3);
    assert_eq!(
        first
            .targets
            .iter()
            .map(|target| target.damage)
            .sum::<u64>(),
        first.total_damage
    );
    assert_eq!(run(), first);

    let full = archive.dpr_readiness_with_seed(&saved.id, 42).unwrap();
    assert_eq!(full.seed, 42);
    assert_eq!(full.scenarios.len(), 3);
    assert_eq!(full.scenarios[0].id, "single");
    assert_eq!(full.scenarios[0].result.targets.len(), 1);
    assert_eq!(full.scenarios[1].id, "three");
    assert_eq!(full.scenarios[1].result.targets.len(), 3);
    assert_eq!(full.scenarios[2].id, "five");
    assert_eq!(full.scenarios[2].result.targets.len(), 5);
    assert_eq!(full.scenarios[1].result, first);

    let mut distinct_totals = std::collections::BTreeSet::new();
    for seed in 1..=20 {
        let run = archive.dpr_readiness_with_seed(&saved.id, seed).unwrap();
        distinct_totals.insert(run.result.unwrap().total_damage);
    }
    assert!(
        distinct_totals.len() > 1,
        "expected different RNG seeds to produce varying DPR totals"
    );

    let acheron = "character.1308";
    let mut edit = archive.profile(acheron).unwrap().edit;
    edit.affinitive_eidolon = true;
    archive.save(acheron, edit).unwrap();
    let slots = [Some(arlan.into()), Some(acheron.into()), None, None];
    let mixed = archive.save_team(None, "有未接入配置", &slots).unwrap();
    let checked = archive.dpr_readiness(&mixed.id).unwrap();
    assert_eq!(checked.unsupported_characters, ["黄泉"]);
    assert!(checked.result.is_none());
}

#[cfg(bundled_catalog)]
#[test]
fn every_frozen_official_variant_runs_from_a_saved_loadout() {
    use star_rail_battle_core::supports_official_dpr_variant;

    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();

    assert_eq!(catalog.characters.len(), 94);
    let mut replayed = 0;
    for (form_id, character) in &catalog.characters {
        for variant in character.variants.keys() {
            assert!(
                supports_official_dpr_variant(form_id, variant),
                "{form_id}/{variant}: battle kit is missing"
            );
            profiles.ensure_profile(form_id).unwrap();
            let loadout = catalog.default_loadout_at(form_id, variant, 80, 6).unwrap();
            profiles
                .save_preset(form_id, variant, &loadout, true)
                .unwrap();
            let team = archive
                .save_team(None, form_id, &[Some(form_id.clone()), None, None, None])
                .unwrap();
            let checked = archive
                .dpr_readiness(&team.id)
                .unwrap_or_else(|error| panic!("{form_id}/{variant}: {error}"));
            let result = checked
                .result
                .unwrap_or_else(|| panic!("{form_id}/{variant}: unsupported saved loadout"));
            assert_eq!(result.characters[0].unit_id, *form_id);
            assert_eq!(
                result
                    .targets
                    .iter()
                    .map(|target| target.damage)
                    .sum::<u64>(),
                result.total_damage,
                "{form_id}/{variant}"
            );
            replayed += 1;
        }
    }
    assert_eq!(replayed, 104);
}

#[cfg(bundled_catalog)]
#[test]
fn saved_aglaea_accepts_fractional_flat_hp_at_lower_talent_levels() {
    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let aglaea = "character.1402";
    profiles.ensure_profile(aglaea).unwrap();
    let mut loadout = catalog.default_loadout_at(aglaea, "base", 80, 6).unwrap();
    let team = archive
        .save_team(
            None,
            "衣匠低级天赋",
            &[Some(aglaea.into()), None, None, None],
        )
        .unwrap();

    for level in [2, 4] {
        loadout
            .config
            .skill_levels
            .insert("skill.140204".into(), level);
        profiles
            .save_preset(aglaea, "base", &loadout, true)
            .unwrap();
        let readiness = archive.dpr_readiness(&team.id).unwrap();
        assert!(readiness.unsupported_characters.is_empty());
        let result = readiness.result.unwrap();
        assert!(
            result
                .targets
                .iter()
                .flat_map(|target| &target.hits)
                .any(|hit| hit.source_id == "character.1402:garmentmaker")
        );
    }
}

#[cfg(bundled_catalog)]
#[test]
fn saved_yao_guang_runs_elation_from_low_skill_levels() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let yao_guang = "character.1502";
    profiles.ensure_profile(yao_guang).unwrap();
    let mut loadout = catalog
        .default_loadout_at(yao_guang, "base", 80, 6)
        .unwrap();
    loadout.config.eidolon = 0;
    for level in loadout.config.skill_levels.values_mut() {
        *level = 1;
    }
    profiles
        .save_preset(yao_guang, "低级技能", &loadout, true)
        .unwrap();
    let team = archive
        .save_team(
            None,
            "爻光低级技能",
            &[Some(yao_guang.into()), None, None, None],
        )
        .unwrap();
    let capture = || {
        let readiness = archive.dpr_readiness(&team.id).unwrap();
        assert!(readiness.unsupported_characters.is_empty());
        readiness.result.unwrap()
    };
    let result = capture();
    assert_eq!(result, capture());
    assert!(
        result
            .targets
            .iter()
            .flat_map(|target| &target.hits)
            .any(|hit| hit.kind == DamageKind::Elation
                && hit.action == Action::ElationSkill
                && hit.source_id == yao_guang)
    );
    assert_eq!(result.characters[0].own_damage, result.total_damage);
}

#[cfg(bundled_catalog)]
#[test]
fn saved_hyacine_runs_fractional_skill_and_sprite_healing_coefficients() {
    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let hyacine = "character.1409";
    profiles.ensure_profile(hyacine).unwrap();
    let mut loadout = catalog.default_loadout_at(hyacine, "base", 80, 6).unwrap();
    let team = archive
        .save_team(
            None,
            "风堇低等级配装",
            &[Some(hyacine.into()), None, None, None],
        )
        .unwrap();
    for level in [3, 7] {
        for id in ["skill.140902", "skill.140903"] {
            loadout.config.skill_levels.insert(id.into(), level);
        }
        loadout
            .config
            .skill_levels
            .insert("skill.1140903".into(), level.min(6));
        profiles
            .save_preset(hyacine, "base", &loadout, true)
            .unwrap();
        let readiness = archive.dpr_readiness(&team.id).unwrap();
        assert!(readiness.unsupported_characters.is_empty());
        let result = readiness.result.unwrap();
        assert!(
            result
                .targets
                .iter()
                .flat_map(|target| &target.hits)
                .any(|hit| { hit.source_id == "character.1409:little-ica" && hit.amount > 0 })
        );
    }
}

#[cfg(bundled_catalog)]
#[test]
fn saved_sparxie_and_yao_guang_share_aha_from_low_skill_levels() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let [sparxie, yao] = ["character.1501", "character.1502"];
    for (id, eidolon) in [(sparxie, 2), (yao, 0)] {
        profiles.ensure_profile(id).unwrap();
        let mut loadout = catalog.default_loadout_at(id, "base", 80, 6).unwrap();
        loadout.config.eidolon = eidolon;
        for level in loadout.config.skill_levels.values_mut() {
            *level = 1;
        }
        profiles
            .save_preset(id, "低级技能", &loadout, true)
            .unwrap();
    }
    let team = archive
        .save_team(
            None,
            "火花与爻光",
            &[Some(sparxie.into()), Some(yao.into()), None, None],
        )
        .unwrap();
    let capture = || {
        let readiness = archive.dpr_readiness(&team.id).unwrap();
        assert!(readiness.unsupported_characters.is_empty());
        readiness.result.unwrap()
    };
    let result = capture();
    assert_eq!(result, capture());
    for unit in [sparxie, yao] {
        assert!(
            result
                .targets
                .iter()
                .flat_map(|target| &target.hits)
                .any(|hit| {
                    hit.source_id == unit
                        && hit.kind == DamageKind::Elation
                        && hit.action == Action::ElationSkill
                })
        );
    }
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|unit| unit.own_damage + unit.assist_damage)
            .sum::<u64>()
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_aeon_aha_ascends_elation_and_replays_true_damage_at_low_skill_levels() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let archive = &mut CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let [aha, sparxie, yao] = ["character.1511", "character.1501", "character.1502"];
    for (id, eidolon) in [(aha, 2), (sparxie, 2), (yao, 0)] {
        profiles.ensure_profile(id).unwrap();
        let mut loadout = catalog.default_loadout_at(id, "base", 80, 6).unwrap();
        loadout.config.eidolon = eidolon;
        for level in loadout.config.skill_levels.values_mut() {
            *level = 1;
        }
        profiles
            .save_preset(id, "低级欢愉技能", &loadout, true)
            .unwrap();
    }
    let team = archive
        .save_team(
            None,
            "阿哈与两位欢愉队友",
            &[
                Some(aha.into()),
                Some(sparxie.into()),
                Some(yao.into()),
                None,
            ],
        )
        .unwrap();
    let replay = || {
        let readiness = archive.dpr_readiness(&team.id).unwrap();
        assert!(readiness.unsupported_characters.is_empty());
        readiness.result.unwrap()
    };
    let result = replay();
    assert_eq!(result, replay());
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    for unit in [aha, sparxie, yao] {
        assert!(hits().any(|hit| hit.source_id == unit
            && hit.kind == DamageKind::Elation
            && hit.action == Action::ElationSkill));
    }
    assert!(hits().any(|hit| hit.source_id == aha
        && hit.kind == DamageKind::Elation
        && hit.action == Action::Ultimate));
    assert!(hits().any(|hit| hit.source_id == aha
        && hit.kind == DamageKind::TrueDamage
        && hit.action == Action::ElationSkill));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|unit| unit.own_damage + unit.assist_damage)
            .sum::<u64>()
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_evernight_and_remembrance_replay_two_real_memosprites() {
    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let [evernight, remembrance] = ["character.1413", "trailblazer.remembrance"];
    profiles.ensure_profile(evernight).unwrap();
    let mut loadout = catalog
        .default_loadout_at(evernight, "base", 80, 6)
        .unwrap();
    loadout.config.eidolon = 2;
    for level in loadout.config.skill_levels.values_mut() {
        *level = 1;
    }
    profiles
        .save_preset(evernight, "低等级技能", &loadout, true)
        .unwrap();
    let team = archive
        .save_team(
            None,
            "长夜与迷迷",
            &[Some(evernight.into()), Some(remembrance.into()), None, None],
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    assert_eq!(result, run());
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.source_id == "character.1413:evey" && hit.amount > 0));
    assert!(hits().any(|hit| {
        hit.source_id == "trailblazer.remembrance:mem"
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == evernight && credit.amount > 0)
    }));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|unit| unit.own_damage + unit.assist_damage)
            .sum::<u64>()
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_permansor_uses_fractional_shields_and_keeps_bondmate_provenance() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let [permansor, herta] = ["character.1414", "character.1013"];
    profiles.ensure_profile(permansor).unwrap();
    let mut loadout = catalog
        .default_loadout_at(permansor, "base", 80, 6)
        .unwrap();
    loadout.config.eidolon = 2;
    for skill in ["skill.141402", "skill.141403", "skill.141404"] {
        loadout.config.skill_levels.insert(skill.into(), 7);
    }
    profiles
        .save_preset(permansor, "base", &loadout, true)
        .unwrap();
    let team = archive
        .save_team(
            None,
            "同袍与龙灵",
            &[Some(permansor.into()), Some(herta.into()), None, None],
        )
        .unwrap();

    let run = || {
        let readiness = archive.dpr_readiness(&team.id).unwrap();
        assert!(readiness.unsupported_characters.is_empty());
        readiness.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.source_id == permansor && hit.kind == DamageKind::FollowUp));
    assert!(hits().any(|hit| {
        hit.source_id == herta
            && hit.kind == DamageKind::Additional
            && hit.action == Action::Skill
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == permansor && credit.amount > 0)
    }));
    assert_eq!(result, run());
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|role| role.own_damage + role.assist_damage)
            .sum::<u64>()
    );
}

#[cfg(bundled_catalog)]
#[test]
fn next_gold_evaluates_eight_upgrades_across_1_3_5_targets() {
    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let slots = [
        Some("character.1401".into()),
        Some("character.1403".into()),
        Some("character.1405".into()),
        Some("character.1414".into()),
    ];
    let team = archive.save_team(None, "下一个金测试", &slots).unwrap();

    let baseline = archive.dpr_readiness_with_seed(&team.id, 1337).unwrap();
    assert_eq!(baseline.scenarios.len(), 3);

    let next_gold = archive.dpr_next_gold_with_seed(&team.id, 1337).unwrap();
    assert_eq!(next_gold.seed, 1337);
    assert_eq!(next_gold.options.len(), 8);
    for option in &next_gold.options {
        assert!(
            option.unavailable_reason.is_none(),
            "expected option {} to be available",
            option.id
        );
        assert_eq!(option.scenarios.len(), 3);
        assert_eq!(option.scenarios[0].id, "single");
        assert_eq!(option.scenarios[1].id, "three");
        assert_eq!(option.scenarios[2].id, "five");
        assert!(option.scenarios[1].result.total_damage > 0);
    }
    assert_eq!(next_gold.options[0].kind, "eidolon");
    assert_eq!(next_gold.options[1].kind, "light_cone");
}
