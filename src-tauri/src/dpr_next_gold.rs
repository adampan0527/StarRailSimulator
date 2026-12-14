//! Evaluates "+1 gold" upgrades (eidolon +1 or signature light cone) for a saved team's DPR.

use serde::Serialize;
use star_rail_battle_core::{OfficialCharacter, OfficialEquipment};
use star_rail_profiles::{Catalog, FrozenCharacter, signature_light_cone_id};

use crate::character_archive::{CharacterArchive, Error, TeamDprScenarioResult, run_dpr_scenarios};

#[derive(Serialize)]
pub struct NextGoldOption {
    pub id: String,
    pub slot_index: usize,
    pub character_id: String,
    pub character_name: String,
    pub kind: &'static str,
    pub tab_label: String,
    pub detail: String,
    pub unavailable_reason: Option<String>,
    pub scenarios: Vec<TeamDprScenarioResult>,
}

#[derive(Serialize)]
pub struct TeamNextGoldDpr {
    pub seed: u32,
    pub options: Vec<NextGoldOption>,
}

impl CharacterArchive {
    pub fn dpr_next_gold_with_seed(
        &self,
        team_id: &str,
        seed: u32,
    ) -> Result<TeamNextGoldDpr, Error> {
        let team = self.archive().freeze_team(team_id)?;
        let catalog = self.archive().catalog();
        let mut base_characters = Vec::with_capacity(team.members.len());
        let mut base_equipment = Vec::with_capacity(team.members.len());
        let mut names = Vec::with_capacity(team.members.len());

        for member in &team.members {
            let entry = catalog.character(&member.character_form_id)?;
            let Some(character) = catalog.dpr_character(member)? else {
                return Ok(TeamNextGoldDpr {
                    seed,
                    options: Vec::new(),
                });
            };
            names.push(entry.name.clone());
            base_characters.push(character);
            base_equipment.push(catalog.dpr_equipment(member)?);
        }

        let mut options = Vec::with_capacity(team.members.len() * 2);
        for (slot_index, member) in team.members.iter().enumerate() {
            let name = &names[slot_index];
            options.push(evaluate_eidolon_upgrade(
                catalog,
                member,
                slot_index,
                name,
                &mut base_characters,
                &base_equipment,
                seed,
            )?);
            options.push(evaluate_light_cone_upgrade(
                catalog,
                member,
                slot_index,
                name,
                &mut base_characters,
                &mut base_equipment,
                seed,
            )?);
        }

        Ok(TeamNextGoldDpr { seed, options })
    }
}

fn evaluate_eidolon_upgrade(
    catalog: &Catalog,
    member: &FrozenCharacter,
    slot_index: usize,
    name: &str,
    characters: &mut [OfficialCharacter],
    equipment: &[OfficialEquipment],
    seed: u32,
) -> Result<NextGoldOption, Error> {
    let current = member.loadout.config.eidolon;
    let id = format!("{}:eidolon", member.character_form_id);
    if current >= 6 {
        return Ok(NextGoldOption {
            id,
            slot_index,
            character_id: member.character_form_id.clone(),
            character_name: name.to_string(),
            kind: "eidolon",
            tab_label: format!("{name} 满魂"),
            detail: format!("{name} 已满星魂（6魂）"),
            unavailable_reason: Some("该角色已满星魂（6魂），无法继续提升星魂。".to_string()),
            scenarios: Vec::new(),
        });
    }

    let next = current + 1;
    let mut upgraded = member.clone();
    upgraded.loadout.config.eidolon = next;
    let Some(mut character) = catalog.dpr_character(&upgraded)? else {
        return Ok(NextGoldOption {
            id,
            slot_index,
            character_id: member.character_form_id.clone(),
            character_name: name.to_string(),
            kind: "eidolon",
            tab_label: format!("{name} {next}魂"),
            detail: format!("{name} {current}魂 → {next}魂"),
            unavailable_reason: Some("当前配置不支持计算该星魂升级。".to_string()),
            scenarios: Vec::new(),
        });
    };
    std::mem::swap(&mut characters[slot_index], &mut character);
    let scenarios = run_dpr_scenarios(characters, equipment, seed);
    std::mem::swap(&mut characters[slot_index], &mut character);
    let scenarios = scenarios?;

    Ok(NextGoldOption {
        id,
        slot_index,
        character_id: member.character_form_id.clone(),
        character_name: name.to_string(),
        kind: "eidolon",
        tab_label: format!("{name} {next}魂"),
        detail: format!("{name} {current}魂 → {next}魂"),
        unavailable_reason: None,
        scenarios,
    })
}

fn evaluate_light_cone_upgrade(
    catalog: &Catalog,
    member: &FrozenCharacter,
    slot_index: usize,
    name: &str,
    characters: &mut [OfficialCharacter],
    equipment: &mut [OfficialEquipment],
    seed: u32,
) -> Result<NextGoldOption, Error> {
    let id = format!("{}:light_cone", member.character_form_id);
    let Some(sig_id) = signature_light_cone_id(&member.character_form_id) else {
        return Ok(NextGoldOption {
            id,
            slot_index,
            character_id: member.character_form_id.clone(),
            character_name: name.to_string(),
            kind: "light_cone",
            tab_label: format!("{name} 专武"),
            detail: format!("{name} 无专属五星光锥"),
            unavailable_reason: Some("该角色没有专属五星光锥。".to_string()),
            scenarios: Vec::new(),
        });
    };

    let sig_name = &catalog.light_cone(sig_id)?.name;
    let mut upgraded = member.clone();
    let (tab_label, detail) = match &member.loadout.config.light_cone {
        Some(cone) if cone.data_id == sig_id => {
            if cone.superimposition >= 5 {
                return Ok(NextGoldOption {
                    id,
                    slot_index,
                    character_id: member.character_form_id.clone(),
                    character_name: name.to_string(),
                    kind: "light_cone",
                    tab_label: format!("{name} 满叠专武"),
                    detail: format!("{name} 专武「{sig_name}」已满叠影（5叠）"),
                    unavailable_reason: Some(
                        "该角色专武已满叠影（5叠），无法继续叠影。".to_string(),
                    ),
                    scenarios: Vec::new(),
                });
            }
            let current = cone.superimposition;
            let next = current + 1;
            let mut next_cone = cone.clone();
            next_cone.superimposition = next;
            upgraded.loadout.config.light_cone = Some(next_cone);
            (
                format!("{name} 专武{next}叠"),
                format!("{name} 专武「{sig_name}」叠影{current} → 叠影{next}"),
            )
        }
        _ => {
            upgraded.loadout.config.light_cone = Some(catalog.default_light_cone(sig_id)?);
            (
                format!("{name} 专武"),
                format!("{name} 装备专武「{sig_name}」（叠影1）"),
            )
        }
    };

    let Some(mut character) = catalog.dpr_character(&upgraded)? else {
        return Ok(NextGoldOption {
            id,
            slot_index,
            character_id: member.character_form_id.clone(),
            character_name: name.to_string(),
            kind: "light_cone",
            tab_label,
            detail,
            unavailable_reason: Some("当前配置不支持计算该专武升级。".to_string()),
            scenarios: Vec::new(),
        });
    };
    let mut upgraded_equipment = catalog.dpr_equipment(&upgraded)?;
    std::mem::swap(&mut characters[slot_index], &mut character);
    std::mem::swap(&mut equipment[slot_index], &mut upgraded_equipment);
    let scenarios = run_dpr_scenarios(characters, equipment, seed);
    std::mem::swap(&mut characters[slot_index], &mut character);
    std::mem::swap(&mut equipment[slot_index], &mut upgraded_equipment);
    let scenarios = scenarios?;

    Ok(NextGoldOption {
        id,
        slot_index,
        character_id: member.character_form_id.clone(),
        character_name: name.to_string(),
        kind: "light_cone",
        tab_label,
        detail,
        unavailable_reason: None,
        scenarios,
    })
}
