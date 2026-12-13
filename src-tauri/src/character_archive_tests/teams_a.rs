//! Bundled-catalog team replay and damage-credit tests (part A).

use crate::{character_archive::CharacterArchive, workbench_tests::TestData};
use star_rail_profiles::Archive;

#[cfg(bundled_catalog)]
#[test]
fn welt_fixed_dpr_uses_default_and_saved_base_variant() {
    let dir = TestData::new();
    let welt = "character.1004";
    let catalog_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../.m03-data/4.7.0/catalog.json"
    );
    let json = std::fs::read_to_string(catalog_path).unwrap();
    let catalog = star_rail_profiles::Catalog::from_json(&json).unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let team = archive
        .save_team(None, "瓦尔特靶场", &[Some(welt.into()), None, None, None])
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let enhanced = run();

    let base = catalog.default_loadout_at(welt, "base", 80, 6).unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog).unwrap();
    let profile = profiles.profile(welt).unwrap();
    assert_eq!(
        profile.presets[&profile.current_preset].variant_id,
        "novaflare"
    );
    profiles.save_preset(welt, "原版", &base, true).unwrap();

    let original = run();
    assert_eq!(original, run());
    assert_eq!(original.characters[0].unit_id, welt);
    assert!(original.total_damage > 0);
    assert!(enhanced.total_damage > original.total_damage);
}

#[cfg(bundled_catalog)]
#[test]
fn fixed_dpr_for_saved_team_credits_pelas_debuff_damage() {
    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let team = archive
        .save_team(
            None,
            "佩拉与巡猎",
            &[
                Some("character.1106".into()),
                Some("character.1013".into()),
                Some("dan_heng.hunt".into()),
                Some("natasha.abundance".into()),
            ],
        )
        .unwrap();
    let checked = archive.dpr_readiness(&team.id).unwrap();
    assert!(checked.unsupported_characters.is_empty());
    let result = checked.result.unwrap();
    assert_eq!(result.characters.len(), 4);
    assert!(result.characters.iter().all(|entry| entry.own_damage > 0));
    assert!(result.characters[0].assist_damage > 0);
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|entry| entry.own_damage + entry.assist_damage)
            .sum::<u64>()
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_team_with_preservation_characters_does_not_counter_idle_dummies() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let saved = archive
        .save_team(
            None,
            "护盾与反击",
            &[
                Some("march_7th.preservation".into()),
                Some("character.1104".into()),
                Some("character.1107".into()),
                None,
            ],
        )
        .unwrap();
    let checked = archive.dpr_readiness(&saved.id).unwrap();
    assert!(checked.unsupported_characters.is_empty());
    let result = checked.result.unwrap();
    assert!(result.characters.iter().all(|actor| actor.own_damage > 0));
    assert!(
        !result
            .targets
            .iter()
            .flat_map(|target| &target.hits)
            .any(|hit| hit.kind == DamageKind::FollowUp)
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_periodic_damage_team_keeps_the_source_for_each_character() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let forms = ["character.1109", "character.1108", "character.1111"];
    let saved = archive
        .save_team(
            None,
            "持续伤害",
            &[
                Some(forms[0].into()),
                Some(forms[1].into()),
                Some(forms[2].into()),
                None,
            ],
        )
        .unwrap();
    let result = archive.dpr_readiness(&saved.id).unwrap().result.unwrap();
    for form in forms {
        assert!(
            result
                .targets
                .iter()
                .flat_map(|target| &target.hits)
                .any(|hit| hit.source_id == form && hit.kind == DamageKind::DamageOverTime),
            "{form}"
        );
    }
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|entry| entry.own_damage + entry.assist_damage)
            .sum::<u64>()
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_break_and_follow_up_team_runs_with_the_frozen_catalog() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let forms = ["character.1003", "character.1206", "character.1209"];
    let saved = archive
        .save_team(
            None,
            "击破与追击",
            &[
                Some(forms[0].into()),
                Some(forms[1].into()),
                Some(forms[2].into()),
                None,
            ],
        )
        .unwrap();
    let run = || archive.dpr_readiness(&saved.id).unwrap().result.unwrap();
    let result = run();
    assert!(result.characters.iter().all(|actor| actor.own_damage > 0));
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.kind == DamageKind::WeaknessBreak));
    assert!(hits().any(|hit| hit.kind == DamageKind::FollowUp && hit.source_id == forms[0]));
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn support_team_credits_actual_buff_damage_and_conserves_the_total() {
    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let himeko = "character.1003";
    let supports = ["character.1009", "character.1101", "character.1202"];
    let team = archive
        .save_team(
            None,
            "同谐归因",
            &[
                Some(himeko.into()),
                Some(supports[0].into()),
                Some(supports[1].into()),
                Some(supports[2].into()),
            ],
        )
        .unwrap();
    let run = || archive.dpr_readiness(&team.id).unwrap().result.unwrap();
    let result = run();
    assert_eq!(result.characters.len(), 4);
    assert!(result.characters[0].own_damage > 0);
    for character in &result.characters[1..] {
        assert!(character.assist_damage > 0, "{}", character.unit_id);
    }
    assert!(
        result
            .targets
            .iter()
            .flat_map(|target| &target.hits)
            .any(|hit| {
                hit.source_id == himeko
                    && hit
                        .credits
                        .iter()
                        .any(|credit| credit.unit_id == supports[2] && credit.amount > 0)
            })
    );
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|entry| entry.own_damage + entry.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(result, run());
}

#[cfg(bundled_catalog)]
#[test]
fn saved_detonation_team_records_the_original_sources_and_support_credits() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [guinaifen, jiaoqiu, kafka, sampo] = [
        "character.1210",
        "character.1218",
        "character.1005",
        "character.1108",
    ];
    let team = archive
        .save_team(
            None,
            "持续伤害引爆",
            &[guinaifen, jiaoqiu, kafka, sampo].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    for source in [guinaifen, jiaoqiu, kafka, sampo] {
        assert!(
            hits().any(|hit| { hit.source_id == source && hit.kind == DamageKind::DamageOverTime }),
            "{source}"
        );
    }
    assert!(result.targets.iter().any(|target| {
        target.hits.iter().enumerate().any(|(index, hit)| {
            hit.source_id == kafka
                && hit.action == Action::Ultimate
                && hit.kind == DamageKind::Direct
                && target.hits[index + 1..]
                    .iter()
                    .take_while(|next| next.av_micros == hit.av_micros)
                    .any(|next| {
                        next.source_id == sampo
                            && next.action == Action::Ultimate
                            && next.kind == DamageKind::DamageOverTime
                    })
        })
    }));
    for support in [guinaifen, jiaoqiu] {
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
    for hit in hits() {
        assert_eq!(
            hit.amount,
            hit.credits.iter().map(|credit| credit.amount).sum::<u32>()
        );
    }
    assert_eq!(
        result.total_damage,
        result
            .targets
            .iter()
            .map(|target| target.damage)
            .sum::<u64>()
    );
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
fn saved_break_support_team_runs_enhanced_basic_and_credits_direct_buffs() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [gallagher, hanya, yukong, himeko] = [
        "character.1301",
        "character.1215",
        "character.1207",
        "character.1003",
    ];
    let mut gallagher_edit = archive.profile(gallagher).unwrap().edit;
    gallagher_edit.eidolon = 1;
    archive.save(gallagher, gallagher_edit).unwrap();
    let saved = archive
        .save_team(
            None,
            "击破与战技点支援",
            &[gallagher, hanya, yukong, himeko].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&saved.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    assert!(result.characters.iter().all(|actor| actor.own_damage > 0));
    assert!(result.targets.iter().any(|target| {
        target.hits.iter().enumerate().any(|(index, hit)| {
            hit.source_id == gallagher
                && hit.action == Action::Ultimate
                && hit.kind == DamageKind::WeaknessBreak
                && target.hits[index + 1..]
                    .iter()
                    .take_while(|next| next.av_micros == hit.av_micros)
                    .any(|next| {
                        next.source_id == gallagher
                            && next.action == Action::Basic
                            && next.kind == DamageKind::Direct
                    })
        })
    }));
    for source in [hanya, yukong] {
        assert!(
            result
                .targets
                .iter()
                .flat_map(|target| &target.hits)
                .any(|hit| {
                    hit.source_id != source
                        && hit.kind == DamageKind::Direct
                        && hit
                            .credits
                            .iter()
                            .any(|credit| credit.unit_id == source && credit.amount > 0)
                }),
            "{source}"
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
}

#[cfg(bundled_catalog)]
#[test]
fn saved_abundance_team_credits_eidolon_damage_bonus_and_resistance_down() {
    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let bailu = "character.1211";
    let luocha = "character.1203";
    let lynx = "character.1110";
    let forms = [bailu, luocha, lynx, "character.1003"];
    for (form, eidolon) in [(bailu, 4), (luocha, 6)] {
        let mut edit = archive.profile(form).unwrap().edit;
        edit.eidolon = eidolon;
        archive.save(form, edit).unwrap();
    }
    let team = archive
        .save_team(None, "治疗与伤害支援", &forms.map(|id| Some(id.into())))
        .unwrap();
    let checked = archive.dpr_readiness(&team.id).unwrap();
    assert!(checked.unsupported_characters.is_empty());
    let result = checked.result.unwrap();
    assert_eq!(
        result
            .characters
            .iter()
            .map(|actor| actor.unit_id.as_str())
            .collect::<Vec<_>>(),
        forms
    );
    for source in [bailu, luocha] {
        assert!(
            result
                .targets
                .iter()
                .flat_map(|target| &target.hits)
                .any(|hit| {
                    hit.source_id != source
                        && hit
                            .credits
                            .iter()
                            .any(|credit| credit.unit_id == source && credit.amount > 0)
                }),
            "{source}"
        );
    }
    assert!(result.characters[2].own_damage > 0);
    assert_eq!(
        result.total_damage,
        result
            .characters
            .iter()
            .map(|actor| actor.own_damage + actor.assist_damage)
            .sum::<u64>()
    );
    assert_eq!(
        result,
        archive.dpr_readiness(&team.id).unwrap().result.unwrap()
    );
}

#[cfg(bundled_catalog)]
#[test]
fn saved_follow_up_team_replays_bounces_and_keeps_each_damage_source() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [misha, moze, xueyi, hanya] = [
        "character.1312",
        "character.1223",
        "character.1214",
        "character.1215",
    ];
    let team = archive
        .save_team(
            None,
            "弹射与追击",
            &[misha, moze, xueyi, hanya].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    let ultimate_hits = || {
        hits().filter(|hit| {
            hit.source_id == misha
                && hit.action == Action::Ultimate
                && hit.kind == DamageKind::Direct
        })
    };
    let ultimate = ultimate_hits().next().unwrap().av_micros;
    assert!(
        ultimate_hits()
            .filter(|hit| hit.av_micros == ultimate)
            .count()
            >= 4
    );
    for teammate in [moze, xueyi] {
        assert!(
            hits().any(|hit| hit.source_id == teammate && hit.kind == DamageKind::FollowUp),
            "{teammate}"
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
}

#[cfg(bundled_catalog)]
#[test]
fn saved_follow_up_team_credits_mozes_prey_on_ratios_talent() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let ratio = "character.1305";
    let moze = "character.1223";
    let forms = [ratio, moze, "character.1106", "character.1110"];
    let team = archive
        .save_team(None, "负面状态与追击", &forms.map(|id| Some(id.into())))
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| {
        hit.source_id == ratio
            && hit.kind == DamageKind::FollowUp
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == moze && credit.amount > 0)
    }));
    assert!(hits().any(|hit| hit.source_id == moze && hit.kind == DamageKind::FollowUp));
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
fn saved_follow_up_team_tracks_numby_and_debt_assists() {
    use star_rail_battle_core::DamageKind;

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [ratio, topaz, march, moze] = [
        "character.1305",
        "character.1112",
        "march_7th.hunt",
        "character.1223",
    ];
    let team = archive
        .save_team(
            None,
            "账账与师父",
            &[ratio, topaz, march, moze].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    assert!(hits().any(|hit| hit.source_id == topaz && hit.kind == DamageKind::FollowUp));
    assert!(hits().any(|hit| {
        hit.source_id == ratio
            && hit.kind == DamageKind::FollowUp
            && hit
                .credits
                .iter()
                .any(|credit| credit.unit_id == topaz && credit.amount > 0)
    }));
    assert!(hits().any(|hit| hit.source_id == march && hit.kind == DamageKind::Direct));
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
fn saved_team_replays_summons_flying_aureus_and_arcana() {
    use star_rail_battle_core::{Action, DamageKind};

    let dir = TestData::new();
    let mut archive = CharacterArchive::installed(dir.path()).unwrap();
    let [jing_yuan, feixiao, black_swan, topaz] = [
        "character.1204",
        "character.1220",
        "character.1307",
        "character.1112",
    ];
    let team = archive
        .save_team(
            None,
            "召唤、飞黄与奥迹",
            &[jing_yuan, feixiao, black_swan, topaz].map(|id| Some(id.into())),
        )
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        checked.result.unwrap()
    };
    let result = run();
    let hits = || result.targets.iter().flat_map(|target| &target.hits);
    for source in [jing_yuan, topaz] {
        assert!(hits().any(|hit| hit.source_id == source && hit.kind == DamageKind::FollowUp));
    }
    assert!(hits().any(|hit| {
        hit.source_id == feixiao && hit.action == Action::Ultimate && hit.kind == DamageKind::Direct
    }));
    assert!(
        hits().any(|hit| hit.source_id == black_swan && hit.kind == DamageKind::DamageOverTime)
    );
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
fn black_swan_preserves_arcana_sources_with_both_saved_variants() {
    use star_rail_battle_core::DamageKind;
    use star_rail_profiles::Catalog;

    let dir = TestData::new();
    let black_swan = "character.1307";
    let catalog =
        Catalog::from_json(include_str!("../../../.m03-data/4.7.0/catalog.json")).unwrap();
    let mut archive = CharacterArchive::open(dir.path(), catalog.clone()).unwrap();
    let forms = [
        black_swan,
        "character.1005",
        "character.1108",
        "character.1210",
    ];
    let team = archive
        .save_team(None, "奥迹与引爆", &forms.map(|id| Some(id.into())))
        .unwrap();
    let run = || {
        let checked = archive.dpr_readiness(&team.id).unwrap();
        assert!(checked.unsupported_characters.is_empty());
        let result = checked.result.unwrap();
        assert!(
            result
                .targets
                .iter()
                .flat_map(|target| &target.hits)
                .any(|hit| {
                    hit.source_id == black_swan && hit.kind == DamageKind::DamageOverTime
                })
        );
        assert_eq!(
            result.total_damage,
            result
                .characters
                .iter()
                .map(|actor| actor.own_damage + actor.assist_damage)
                .sum::<u64>()
        );
        result
    };
    let enhanced = run();
    let base = catalog
        .default_loadout_at(black_swan, "base", 80, 6)
        .unwrap();
    let mut profiles = Archive::open(dir.path().join("profiles.sqlite"), catalog).unwrap();
    let profile = profiles.profile(black_swan).unwrap();
    assert_eq!(
        profile.presets[&profile.current_preset].variant_id,
        "novaflare"
    );
    profiles
        .save_preset(black_swan, "原版", &base, true)
        .unwrap();
    let original = run();
    assert_ne!(enhanced.total_damage, original.total_damage);
    assert_eq!(original, run());
}
