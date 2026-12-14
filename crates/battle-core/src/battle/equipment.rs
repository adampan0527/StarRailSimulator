//! Equipped light cone and relic set combat trigger effects.

mod light_cones;
mod relic_sets;
#[cfg(test)]
mod tests;

use crate::{
    Action, DamageKind,
    fixture::{Element, Target},
};

use super::{
    Battle,
    support::{OffenseBuffs, OffenseContext},
};

/// Equipped light cone with superimposition-resolved parameters (only when path matches wearer).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfficialLightCone {
    pub cone_id: String,
    pub superimposition: u8,
    pub parameters: Vec<f64>,
}

impl OfficialLightCone {
    pub(super) fn param(&self, index: usize) -> f64 {
        self.parameters.get(index).copied().unwrap_or_default()
    }

    pub(super) fn param_bp(&self, index: usize) -> u32 {
        (self.param(index) * 10_000.0).round().max(0.0) as u32
    }

    pub(super) fn param_u32(&self, index: usize) -> u32 {
        self.param(index).round().max(0.0) as u32
    }

    pub(super) fn param_u8(&self, index: usize) -> u8 {
        self.param(index).round().clamp(0.0, 255.0) as u8
    }
}

/// Active equipment snapshot passed from the profile layer into battle preparation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfficialEquipment {
    pub light_cone: Option<OfficialLightCone>,
    pub relic_sets: Vec<(String, u8)>,
}

impl OfficialEquipment {
    pub(super) fn set_pieces(&self, set_id: &str) -> u8 {
        self.relic_sets
            .iter()
            .find(|(id, _)| id == set_id)
            .map_or(0, |&(_, count)| count)
    }

    pub(super) fn has_set(&self, set_id: &str, required: u8) -> bool {
        self.set_pieces(set_id) >= required
    }
}

/// Per-unit runtime state for relic set and light cone combat triggers.
#[derive(Clone, Default)]
pub(super) struct EquipmentState {
    pub first_attack_done: bool,
    pub champion_stacks: u8,
    pub firesmith_next_fire: bool,
    pub longevous_stacks: u8,
    pub longevous_expires_turn: u32,
    pub grand_duke_stacks: u8,
    pub grand_duke_expires_turn: u32,
    pub pioneer_doubled_expires_turn: u32,
    pub valorous_ult_expires_turn: u32,
    pub sacerdos_stacks: u8,
    pub sacerdos_expires_turn: u32,
    pub scholar_next_skill: bool,
    pub warrior_goddess_expires_turn: u32,
    pub warrior_goddess_last_turn: u32,
    pub captain_help_stacks: u8,
    pub deliverer_active: bool,
    pub diviner_elation_triggered: bool,
    pub navigator_stacks: u8,
    pub smelter_combust_expires_turn: u32,
    pub smelter_ready: bool,
    pub sigonia_stacks: u8,
    pub duran_stacks: u8,
    pub kalpagni_expires_turn: u32,
    pub livestream_expires_turn: u32,
    pub city_of_stars_defeat_active: bool,
    pub poet_crit_rate_bp: u32,
    pub diviner_crit_rate_bp: u32,
    pub izumo_active: bool,
    pub starfall_active: bool,
    pub lc_stacks: u8,
    pub lc_secondary_stacks: u8,
    pub lc_flag: bool,
    pub lc_cooldown_turn: u32,
    pub lc_buff_expires_turn: u32,
}

impl Battle<'_> {
    pub(in crate::battle) fn equipment_on_battle_start(&mut self, actor: usize) {
        if actor >= self.plan.ally_count {
            return;
        }
        relic_sets::on_battle_start(self, actor);
        light_cones::on_battle_start(self, actor);
    }

    pub(in crate::battle) fn equipment_on_turn_start(&mut self, actor: usize) {
        if actor >= self.plan.ally_count {
            return;
        }
        relic_sets::on_turn_start(self, actor);
        light_cones::on_turn_start(self, actor);
    }

    pub(in crate::battle) fn equipment_before_action(
        &mut self,
        actor: usize,
        action: Action,
        primary_target: Option<usize>,
        target_mode: Target,
    ) {
        if actor >= self.plan.ally_count {
            return;
        }
        relic_sets::before_action(self, actor, action, primary_target, target_mode);
        light_cones::before_action(self, actor, action, primary_target, target_mode);
    }

    pub(in crate::battle) fn equipment_after_action(
        &mut self,
        actor: usize,
        action: Action,
        primary_target: Option<usize>,
        target_mode: Target,
    ) {
        if actor >= self.plan.ally_count {
            return;
        }
        relic_sets::after_action(self, actor, action, primary_target, target_mode);
        light_cones::after_action(self, actor, action, primary_target, target_mode);
    }

    pub(in crate::battle) fn equipment_on_hit_dealt(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        kind: DamageKind,
        origin: Option<Action>,
    ) {
        let owner = self.memosprite_owner(actor).unwrap_or(actor);
        if owner >= self.plan.ally_count || !self.enemies().contains(&target) {
            return;
        }
        relic_sets::on_hit_dealt(self, owner, actor, target, element, kind, origin);
        light_cones::on_hit_dealt(self, owner, actor, target, element, kind, origin);
    }

    pub(in crate::battle) fn equipment_on_follow_up(&mut self, actor: usize) {
        let owner = self.memosprite_owner(actor).unwrap_or(actor);
        if owner >= self.plan.ally_count {
            return;
        }
        relic_sets::on_follow_up(self, owner);
        light_cones::on_follow_up(self, owner);
    }

    pub(in crate::battle) fn equipment_on_weakness_break(&mut self, actor: usize, target: usize) {
        let owner = self.memosprite_owner(actor).unwrap_or(actor);
        if owner >= self.plan.ally_count {
            return;
        }
        relic_sets::on_weakness_break(self, owner, target);
        light_cones::on_weakness_break(self, owner, target);
    }

    pub(in crate::battle) fn equipment_on_enemy_defeated(&mut self, killer: usize, target: usize) {
        let owner = self.memosprite_owner(killer).unwrap_or(killer);
        relic_sets::on_enemy_defeated(self, owner, target);
        light_cones::on_enemy_defeated(self, owner, target);
    }

    pub(in crate::battle) fn equipment_on_ally_hit_or_hp_loss(&mut self, target: usize) {
        if target >= self.plan.ally_count {
            return;
        }
        relic_sets::on_ally_hit_or_hp_loss(self, target);
        light_cones::on_ally_hit_or_hp_loss(self, target);
    }

    pub(in crate::battle) fn equipment_on_heal(&mut self, actor: usize, target: usize) {
        let owner = self.memosprite_owner(actor).unwrap_or(actor);
        if owner >= self.plan.ally_count || !self.is_party_unit(target) {
            return;
        }
        relic_sets::on_heal(self, owner, actor, target);
        light_cones::on_heal(self, owner, actor, target);
    }

    pub(in crate::battle) fn add_equipment_offense_buffs(
        &self,
        bonuses: &mut OffenseBuffs,
        source: usize,
        context: OffenseContext,
    ) {
        if source >= self.plan.ally_count || self.units[source].hp == 0 {
            return;
        }
        relic_sets::add_offense_buffs(self, bonuses, source, context);
        light_cones::add_offense_buffs(self, bonuses, source, context);
    }

    pub(in crate::battle) fn equipment_speed_bonus_bp(&self, actor: usize) -> u32 {
        if actor >= self.plan.ally_count {
            return 0;
        }
        relic_sets::speed_bonus_bp(self, actor)
            .saturating_add(light_cones::speed_bonus_bp(self, actor))
    }
}
