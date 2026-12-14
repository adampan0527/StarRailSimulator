//! Unit tests for relic set and light cone combat triggers.

use crate::{
    CombatPath, CombatType, Element, OfficialCharacter, OfficialEquipment, OfficialLightCone,
    OfficialStats, PreparedBattle, STANDARD_DPR_SCENARIO, calculate_dpr,
};

fn seele_character() -> OfficialCharacter {
    let mut skill_parameters = std::collections::BTreeMap::new();
    skill_parameters.insert("skill.110201".into(), vec![1.0]);
    skill_parameters.insert("skill.110202".into(), vec![2.2, 0.25, 2.0]);
    skill_parameters.insert("skill.110203".into(), vec![4.25]);
    skill_parameters.insert("skill.110204".into(), vec![0.8, 1.0]);
    OfficialCharacter {
        unit_id: "character.1102".into(),
        form_id: "character.1102".into(),
        combat_type: CombatType {
            path: CombatPath::Hunt,
            element: Element::Quantum,
        },
        energy_capacity: 120,
        level: 80,
        stats: OfficialStats {
            hp: 3_000,
            base_hp: 1_000,
            attack: 3_000,
            base_attack: 1_200,
            defense: 900,
            base_defense: 400,
            base_aggro: 75,
            base_speed_micros: 115_000_000,
            speed_micros: 140_000_000,
            crit_rate_bp: 7_500,
            crit_damage_bp: 15_000,
            element_damage_bp: [0; Element::COUNT],
            elation_bp: 0,
            break_effect_bp: 0,
            effect_hit_rate_bp: 0,
            energy_regeneration_bp: 10_000,
            healing_bp: 0,
            effect_resistance_bp: 0,
        },
        skill_parameters,
        eidolon: 0,
        enabled_trace_ids: Vec::new(),
    }
}

#[test]
fn genius_and_rutilant_sets_increase_dpr() {
    let team = [seele_character()];
    let baseline = PreparedBattle::official_dpr(&team, 42, 3).unwrap();
    let base_dpr = calculate_dpr(
        &baseline,
        &STANDARD_DPR_SCENARIO.toughness,
        STANDARD_DPR_SCENARIO.cycles,
    )
    .unwrap();

    let eq = [OfficialEquipment {
        light_cone: None,
        relic_sets: vec![("set.108".into(), 4), ("set.309".into(), 2)],
    }];
    let equipped = PreparedBattle::official_dpr_with_equipment(&team, &eq, 42, 3).unwrap();
    let eq_dpr = calculate_dpr(
        &equipped,
        &STANDARD_DPR_SCENARIO.toughness,
        STANDARD_DPR_SCENARIO.cycles,
    )
    .unwrap();

    assert!(
        eq_dpr.total_damage > base_dpr.total_damage,
        "expected Genius 4pc + Rutilant 2pc to raise damage: {} vs {}",
        eq_dpr.total_damage,
        base_dpr.total_damage
    );
}

#[test]
fn hunt_light_cone_combat_trigger_increases_dpr() {
    let team = [seele_character()];
    let baseline = PreparedBattle::official_dpr(&team, 42, 3).unwrap();
    let base_dpr = calculate_dpr(
        &baseline,
        &STANDARD_DPR_SCENARIO.toughness,
        STANDARD_DPR_SCENARIO.cycles,
    )
    .unwrap();

    let eq = [OfficialEquipment {
        light_cone: Some(OfficialLightCone {
            cone_id: "cone.23001".into(),
            superimposition: 1,
            parameters: vec![0.18, 10.0, 0.06, 0.12, 6.0],
        }),
        relic_sets: Vec::new(),
    }];
    let equipped = PreparedBattle::official_dpr_with_equipment(&team, &eq, 42, 3).unwrap();
    let eq_dpr = calculate_dpr(
        &equipped,
        &STANDARD_DPR_SCENARIO.toughness,
        STANDARD_DPR_SCENARIO.cycles,
    )
    .unwrap();

    assert!(
        eq_dpr.total_damage > base_dpr.total_damage,
        "expected In the Night combat trigger to raise damage: {} vs {}",
        eq_dpr.total_damage,
        base_dpr.total_damage
    );
}
