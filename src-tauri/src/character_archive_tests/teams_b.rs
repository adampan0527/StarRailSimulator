//! Bundled-catalog team replay and damage-credit tests (part B).

use crate::{character_archive::CharacterArchive, workbench_tests::TestData};
use star_rail_profiles::{Archive, LightConeEquipment};

#[cfg(bundled_catalog)]
#[test]
fn saved_quantum_team_credits_matrix_and_defense_debuffs() {
    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(
        "../../../.m03-data/4.7.0/catalog.json"
    ))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let [seele, silver_wolf, fu_xuan, arlan] = [
        "character.1102",
        "character.1006",
        "character.1208",
        "character.1008",
    ];
    let mut edit = archive.profile(fu_xuan).unwrap().edit;
    edit.eidolon = 1;
    archive.save(fu_xuan, edit).unwrap();
    let team = archive
        .save_team(
            None,
            "量子配队",
            &[seele, silver_wolf, fu_xuan, arlan].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    assert!(result.characters[0].own_damage > 0);
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    for support in [silver_wolf, fu_xuan] {
        assert!(
            hits().any(|hit| {
                hit.source_id != support
                    && hit
                        .credits
                        .iter()
                        .any(|credit| credit.unit_id == support && credit.amount > 0)
            }),
            "{support}"
        );
    }
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());

    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    for form in [seele, silver_wolf] {
        let profile = profiles.profile(form).unwrap();
        assert_eq!(
            profile.presets[&profile.current_preset].variant_id,
            "novaflare"
        );
        let loadout = catalog.default_loadout_at(form, "base", 80, 6).unwrap();
        profiles.save_preset(form, "原版", &loadout, true).unwrap();
    }
    let original = run();
    assert_ne!(result.total_damage, original.total_damage);
    assert!(original.characters[0].own_damage > 0);
    assert_eq!(original, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_slashed_dream_and_sparkles_assists() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [acheron, aventurine, sparkle, silver_wolf] = [
        "character.1308",
        "character.1304",
        "character.1306",
        "character.1006",
    ];
    let mut edit = archive.profile(aventurine).unwrap().edit;
    edit.eidolon = 2;
    archive.save(aventurine, edit).unwrap();
    let team = archive
        .save_team(
            None,
            "残梦与护盾支援",
            &[acheron, aventurine, sparkle, silver_wolf].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| {
        hit.source_id == acheron && hit.action == Action::Ultimate && hit.kind == DamageKind::Direct
    }));
    assert!(hits().any(|hit| {
        hit.source_id == acheron
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == sparkle && credit.amount > 0)
    }));
    assert!(hits().any(|hit| {
        hit.source_id == acheron
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == aventurine && credit.amount > 0)
    }));
    assert!(hits().any(|hit| hit.source_id == aventurine && hit.amount > 0));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_tile_attacks_with_energy_and_skill_point_support() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [qingque, sparkle, huohuo, argenti] = [
        "character.1201",
        "character.1306",
        "character.1217",
        "character.1302",
    ];
    for (actor, eidolon) in [(qingque, 4), (sparkle, 4)] {
        let mut edit = archive.profile(actor).unwrap().edit;
        edit.eidolon = eidolon;
        archive.save(actor, edit).unwrap();
    }
    let team = archive
        .save_team(
            None,
            "琼玉牌与回能支援",
            &[qingque, sparkle, huohuo, argenti].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.source_id == qingque && hit.kind == DamageKind::FollowUp));
    assert!(hits().any(|hit| hit.source_id == argenti && hit.action == Action::EnhancedUltimate));
    for support in [sparkle, huohuo] {
        assert!(hits().any(|hit| {
            [qingque, argenti].contains(&hit.source_id.as_str())
                && hit
                    .credits
                    .iter()
                    .any(|credit| credit.unit_id == support && credit.amount > 0)
        }));
    }
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_lightning_lord_with_three_harmony_supports() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [jing_yuan, ruan_mei, robin, sunday] = [
        "character.1204",
        "character.1303",
        "character.1309",
        "character.1313",
    ];
    let team = archive
        .save_team(
            None,
            "协奏与神君",
            &[jing_yuan, ruan_mei, robin, sunday].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| {
        hit.source_id == jing_yuan && hit.kind == DamageKind::FollowUp && hit.amount > 0
    }));
    assert!(hits().any(|hit| hit.source_id == robin && hit.kind == DamageKind::Additional));
    for support in [ruan_mei, robin, sunday] {
        assert!(hits().any(|hit| {
            hit.source_id == jing_yuan
                && hit
                    .credits
                    .iter()
                    .any(|credit| credit.unit_id == support && credit.amount > 0)
        }));
    }
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_hp_consumption_and_boothills_breaks() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [blade, jingliu, boothill, ruan_mei] = [
        "character.1205",
        "character.1212",
        "character.1315",
        "character.1303",
    ];
    let mut edit = archive.profile(blade).unwrap().edit;
    edit.eidolon = 6;
    archive.save(blade, edit).unwrap();
    let team = archive
        .save_team(
            None,
            "生命消耗与弱点击破",
            &[blade, jingliu, boothill, ruan_mei].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.source_id == blade && hit.kind == DamageKind::FollowUp));
    assert!(hits().any(|hit| hit.source_id == jingliu && hit.kind == DamageKind::Direct));
    assert!(hits().any(|hit| hit.source_id == boothill && hit.kind == DamageKind::WeaknessBreak));
    assert!(hits().any(|hit| {
        [blade, jingliu, boothill].contains(&hit.source_id.as_str())
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == ruan_mei && credit.amount > 0)
    }));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_super_break_and_lingshas_summon() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [imbibitor_lunae, trailblazer, lingsha, sparkle] = [
        "character.1213",
        "trailblazer.harmony",
        "character.1222",
        "character.1306",
    ];
    let team = archive
        .save_team(
            None,
            "伴舞与浮元",
            &[imbibitor_lunae, trailblazer, lingsha, sparkle].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| {
        hit.source_id == imbibitor_lunae
            && hit.kind == DamageKind::Direct
            && hit.action == Action::Basic
    }));
    assert!(hits().any(|hit| hit.source_id == lingsha && hit.kind == DamageKind::FollowUp));
    assert!(hits().any(|hit| {
        hit.kind == DamageKind::SuperBreak
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == trailblazer && credit.amount > 0)
    }));
    assert!(hits().any(|hit| {
        hit.kind == DamageKind::SuperBreak
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == lingsha && credit.amount > 0)
    }));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_tracks_super_break_providers_alongside_jades_follow_up() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [firefly, fugue, trailblazer, jade] = [
        "character.1310",
        "character.1225",
        "trailblazer.harmony",
        "character.1314",
    ];
    let team = archive
        .save_team(
            None,
            "云火昭与伴舞",
            &[firefly, fugue, trailblazer, jade].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.source_id == jade && hit.kind == DamageKind::FollowUp));
    assert!(hits().any(|hit| hit.source_id == firefly && hit.kind == DamageKind::SuperBreak));
    for provider in [fugue, trailblazer] {
        assert!(hits().any(|hit| {
            hit.kind == DamageKind::SuperBreak
                && hit
                    .credits
                    .iter()
                    .any(|credit| credit.unit_id == provider && credit.amount > 0)
        }));
    }
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_parry_counters_and_erudition_damage() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [yunli, rappa, the_herta, fugue] = [
        "character.1221",
        "character.1317",
        "character.1401",
        "character.1225",
    ];
    let team = archive
        .save_team(
            None,
            "格挡与智识连携",
            &[yunli, rappa, the_herta, fugue].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| {
        hit.source_id == yunli && hit.action == Action::Ultimate && hit.kind == DamageKind::FollowUp
    }));
    assert!(hits().any(|hit| hit.source_id == rappa && hit.kind == DamageKind::SuperBreak));
    assert!(result.targets.iter().all(|target| {
        target
            .hits
            .iter()
            .any(|hit| hit.source_id == the_herta && hit.kind == DamageKind::Direct)
    }));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_memosprite_and_true_damage_providers() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [trailblazer, tribbie, anaxa, the_herta] = [
        "trailblazer.remembrance",
        "character.1403",
        "character.1405",
        "character.1401",
    ];
    let mut edit = archive.profile(tribbie).unwrap().edit;
    edit.eidolon = 1;
    archive.save(tribbie, edit).unwrap();
    let team = archive
        .save_team(
            None,
            "忆灵与同谐结界",
            &[trailblazer, tribbie, anaxa, the_herta].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert_eq!(result.targets.len(), 3);
    assert_eq!(result.characters.len(), 4);
    let mem = format!("{trailblazer}:mem");
    assert!(hits().any(|hit| hit.source_id == mem && hit.amount > 0));
    assert!(hits().any(|hit| hit.source_id == anaxa && hit.kind == DamageKind::Direct));
    for provider in [trailblazer, tribbie] {
        assert!(hits().any(|hit| {
            hit.kind == DamageKind::TrueDamage
                && (hit.source_id == provider
                    || hit
                        .credits
                        .iter()
                        .any(|credit| credit.unit_id == provider && credit.amount > 0))
        }));
    }
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_two_memosprites_vendetta_and_recorded_damage() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [aglaea, mydei, cipher, trailblazer] = [
        "character.1402",
        "character.1404",
        "character.1406",
        "trailblazer.remembrance",
    ];
    for (id, eidolon) in [(aglaea, 1), (mydei, 6)] {
        let mut edit = archive.profile(id).unwrap().edit;
        edit.eidolon = eidolon;
        archive.save(id, edit).unwrap();
    }
    let team = archive
        .save_team(
            None,
            "衣匠、迷迷与逐击真伤",
            &[aglaea, mydei, cipher, trailblazer].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert_eq!(result.targets.len(), 3);
    assert_eq!(result.characters.len(), 4);
    for sprite in ["character.1402:garmentmaker", "trailblazer.remembrance:mem"] {
        assert!(hits().any(|hit| hit.source_id == sprite && hit.amount > 0));
    }
    assert!(hits().any(|hit| {
        hit.source_id == mydei
            && hit.action == star_rail_battle_core::Action::Skill
            && hit.kind == DamageKind::Direct
    }));
    assert!(hits().any(|hit| hit.source_id == cipher && hit.kind == DamageKind::TrueDamage));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|character| character.own_damage + character.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_replays_netherwing_and_little_ica_with_hp_consumption() {
    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [castorice, mydei, hyacine, lingsha] = [
        "character.1407",
        "character.1404",
        "character.1409",
        "character.1222",
    ];
    for (id, eidolon, cone) in [
        (castorice, 2, "cone.23040"),
        (mydei, 6, "cone.23039"),
        (hyacine, 1, "cone.23042"),
        (lingsha, 0, "cone.23013"),
    ] {
        let mut edit = archive.profile(id).unwrap().edit;
        edit.eidolon = eidolon;
        edit.light_cone = Some(LightConeEquipment::Custom(
            star_rail_battle_core::LightCone {
                data_id: cone.into(),
                level: 80,
                ascension: 6,
                superimposition: 1,
            },
        ));
        archive.save(id, edit).unwrap();
    }
    let team = archive
        .save_team(
            None,
            "死龙、小伊卡与失血",
            &[castorice, mydei, hyacine, lingsha].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert_eq!(result.targets.len(), 3);
    assert_eq!(result.characters.len(), 4);
    assert!(hits().any(|hit| hit.source_id == "character.1407:netherwing" && hit.amount > 0));
    assert!(hits().any(|hit| hit.source_id == "character.1409:little-ica" && hit.amount > 0));
    assert!(hits().any(|hit| hit.source_id == mydei && hit.amount > 0));
    assert!(hits().any(|hit| {
        hit.source_id == "character.1407:netherwing"
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == hyacine && credit.amount > 0)
    }));
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|character| character.own_damage + character.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_cerydra_gives_low_level_peerage_to_anaxa() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let catalog = star_rail_profiles::Catalog::from_json(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    )))
    .unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog.clone()).unwrap();
    let [cerydra, anaxa] = ["character.1412", "character.1405"];
    profiles.ensure_profile(cerydra).unwrap();
    let mut loadout = catalog.default_loadout_at(cerydra, "base", 80, 6).unwrap();
    loadout
        .config
        .skill_levels
        .values_mut()
        .for_each(|level| *level = 2);
    profiles
        .save_preset(cerydra, "低档技能", &loadout, true)
        .unwrap();
    let team = archive
        .save_team(
            None,
            "爵位复制",
            &[Some(cerydra.into()), Some(anaxa.into()), None, None],
        )
        .unwrap();
    let capture = || {
        let readiness = archive.dpr_readiness(&team.id).unwrap();
        assert!(readiness.unsupported_characters.is_empty());
        readiness.result.unwrap()
    };
    let result = capture();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.source_id == cerydra && hit.kind == DamageKind::Additional));
    assert!(hits().any(|hit| {
        hit.source_id == anaxa
            && hit.action == Action::Skill
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == cerydra && credit.amount == hit.amount)
    }));
    assert_eq!(result, capture());
    assert_eq!(
        result
            .characters
            .iter()
            .map(|unit| unit.own_damage + unit.assist_damage)
            .sum::<u64>(),
        result.total_damage
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_hysilens_team_replays_zone_detonations_and_keeps_dot_sources() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [hysilens, kafka, black_swan, jiaoqiu] = [
        "character.1410",
        "character.1005",
        "character.1307",
        "character.1218",
    ];
    let mut edit = archive.profile(hysilens).unwrap().edit;
    edit.eidolon = 1;
    archive.save(hysilens, edit).unwrap();
    let team = archive
        .save_team(
            None,
            "海妖结界与持续伤害",
            &[hysilens, kafka, black_swan, jiaoqiu].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    for source in [hysilens, kafka, black_swan, jiaoqiu] {
        assert!(
            hits().any(|hit| hit.source_id == source && hit.kind == DamageKind::DamageOverTime)
        );
    }
    assert!(hits().any(|hit| {
        hit.source_id == kafka
            && hit.kind == DamageKind::DamageOverTime
            && hit.action == Action::Ultimate
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == hysilens && credit.amount > 0)
    }));
    assert_eq!(result, run());
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|character| character.own_damage + character.assist_damage)
            .sum::<u64>()
    );
}
