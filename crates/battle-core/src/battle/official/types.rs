//! Public official character input types, resolved kits, and shared ability structures.

use std::{collections::BTreeMap, sync::Arc};

use crate::{
    Action, BattleError,
    fixture::{Ability, Effect, Element, Stats, Target},
};

use super::{acheron, aeon_aha, castorice, cyrene, feixiao, mechanics::Mechanics, phainon};

/// Static stats resolved by the profile layer before a fixed-target simulation.
pub struct OfficialStats {
    pub hp: u32,
    pub base_hp: u32,
    pub attack: u32,
    pub base_attack: u32,
    pub defense: u32,
    pub base_defense: u32,
    pub base_aggro: u16,
    pub base_speed_micros: u64,
    pub speed_micros: u64,
    pub crit_rate_bp: u32,
    pub crit_damage_bp: u32,
    pub element_damage_bp: [u32; Element::COUNT],
    pub elation_bp: u32,
    pub break_effect_bp: u32,
    pub effect_hit_rate_bp: u32,
    pub energy_regeneration_bp: u32,
    pub healing_bp: u32,
    pub effect_resistance_bp: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CombatPath {
    Destruction,
    Hunt,
    Erudition,
    Harmony,
    Nihility,
    Preservation,
    Abundance,
    Remembrance,
    Elation,
}

impl CombatPath {
    pub fn from_id(id: &str) -> Option<Self> {
        Some(match id {
            "destruction" => Self::Destruction,
            "hunt" => Self::Hunt,
            "erudition" => Self::Erudition,
            "harmony" => Self::Harmony,
            "nihility" => Self::Nihility,
            "preservation" => Self::Preservation,
            "abundance" => Self::Abundance,
            "remembrance" => Self::Remembrance,
            "elation" => Self::Elation,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy)]
pub struct CombatType {
    pub path: CombatPath,
    pub element: Element,
}

/// Frozen effective character parameters from the supported game data version.
pub struct OfficialCharacter {
    pub unit_id: String,
    pub form_id: String,
    pub combat_type: CombatType,
    pub energy_capacity: u32,
    pub level: u16,
    pub stats: OfficialStats,
    pub skill_parameters: BTreeMap<String, Vec<f64>>,
    pub eidolon: u8,
    pub enabled_trace_ids: Vec<String>,
}

impl OfficialCharacter {
    pub(in crate::battle) fn parameters(
        &self,
        id: &str,
        len: usize,
    ) -> Result<&[f64], BattleError> {
        self.skill_parameters
            .get(id)
            .filter(|values| {
                values.len() == len
                    && values
                        .iter()
                        .all(|value| value.is_finite() && *value >= 0.0)
            })
            .map(Vec::as_slice)
            .ok_or_else(|| BattleError::InvalidInput(format!("{}: {id} parameters", self.form_id)))
    }

    pub(in crate::battle) fn resolved_stats(&self) -> Result<Stats, BattleError> {
        let stats = &self.stats;
        if self.level != 80
            || self.eidolon > 6
            || (self.energy_capacity == 0
                && !matches!(
                    self.form_id.as_str(),
                    acheron::FORM
                        | castorice::FORM
                        | cyrene::FORM
                        | aeon_aha::FORM
                        | feixiao::FORM
                        | phainon::FORM
                ))
            || self.energy_capacity > 999
            || stats.hp == 0
            || stats.hp > 100_000
            || stats.base_hp == 0
            || stats.base_hp > stats.hp
            || stats.attack == 0
            || stats.attack > 100_000
            || stats.base_attack == 0
            || stats.base_attack > 100_000
            || stats.defense > 100_000
            || stats.base_defense > 100_000
            || !(1..=1_000).contains(&stats.base_aggro)
            || stats.base_speed_micros == 0
            || stats.speed_micros < stats.base_speed_micros
            || stats.speed_micros > 1_000_000_000
            || [
                stats.crit_rate_bp,
                stats.crit_damage_bp,
                stats.elation_bp,
                stats.break_effect_bp,
                stats.effect_hit_rate_bp,
                stats.energy_regeneration_bp,
                stats.healing_bp,
                stats.effect_resistance_bp,
            ]
            .into_iter()
            .chain(stats.element_damage_bp)
            .any(|ratio| ratio > 100_000)
        {
            return Err(BattleError::InvalidInput(format!(
                "{}: fixed DPR character attributes or level",
                self.form_id
            )));
        }
        Ok(Stats {
            level: self.level,
            hp: stats.hp,
            base_hp: stats.base_hp,
            attack: stats.attack,
            base_attack: stats.base_attack,
            defense: stats.defense,
            base_defense: stats.base_defense,
            base_aggro: stats.base_aggro,
            base_speed_micros: stats.base_speed_micros,
            flat_speed_micros: stats.speed_micros - stats.base_speed_micros,
            resist_bp: [0; Element::COUNT],
            crit_rate_bp: stats.crit_rate_bp,
            crit_damage_bp: stats.crit_damage_bp,
            element_damage_bp: stats.element_damage_bp,
            break_effect_bp: stats.break_effect_bp,
            effect_hit_rate_bp: stats.effect_hit_rate_bp,
            effect_resistance_bp: stats.effect_resistance_bp,
            energy_regeneration_bp: stats.energy_regeneration_bp,
        })
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(in crate::battle) enum SkillPoints {
    Generate,
    Spend,
    Unchanged,
}

pub(in crate::battle) struct OfficialAbility {
    pub target: Target,
    pub energy_milli: u32,
    pub effects: Vec<Effect>,
    pub skill_points: SkillPoints,
}

impl OfficialAbility {
    pub(in crate::battle) fn resolve(&self) -> (Ability<'_>, SkillPoints) {
        (
            Ability {
                target: self.target,
                energy_milli: self.energy_milli,
                effects: &self.effects,
            },
            self.skill_points,
        )
    }
}

pub(in crate::battle) struct OfficialKit {
    pub max_energy_milli: u32,
    pub basic: OfficialAbility,
    pub skill: OfficialAbility,
    pub ultimate: OfficialAbility,
    pub mechanics: Arc<dyn Mechanics>,
}

impl OfficialKit {
    pub fn ability(&self, action: Action) -> Option<(Ability<'_>, SkillPoints)> {
        let ability = match action {
            Action::Basic => &self.basic,
            Action::Skill => &self.skill,
            Action::Ultimate => &self.ultimate,
            Action::EnhancedSkill
            | Action::EnhancedUltimate
            | Action::AssistSkill
            | Action::ElationSkill => return None,
        };
        Some(ability.resolve())
    }
}

pub(in crate::battle) struct MemospriteProfile {
    pub name: &'static str,
    pub stats: crate::fixture::Stats,
}
