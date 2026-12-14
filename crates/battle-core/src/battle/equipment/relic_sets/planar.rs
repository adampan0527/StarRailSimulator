//! Combat trigger effects for all 30 planar ornament sets (set.301–set.330).

use crate::{Action, DamageKind, fixture::Element};

use super::super::super::{
    Battle,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext},
};
use super::{belongs_to_owner, has_active_memosprite, unit_speed_points};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let eq = &battle.plan.units[actor].equipment;
    let speed = unit_speed_points(battle, actor);

    if eq.has_set("set.308", 2) && speed >= 120 {
        battle.advance(actor, 4_000);
    }
    if eq.has_set("set.314", 2)
        && let Some(my_path) = battle.plan.units[actor].combat_type.map(|t| t.path)
    {
        let has_same_path = battle.allies().any(|other| {
            other != actor
                && battle.plan.units[other]
                    .combat_type
                    .is_some_and(|t| t.path == my_path)
        });
        battle.units[actor].equipment_state.izumo_active = has_same_path;
    }
    if eq.has_set("set.327", 2) {
        let is_express = |u: usize| {
            matches!(
                battle.plan.units[u].official_form.as_deref(),
                Some(
                    "character.1001"
                        | "character.1002"
                        | "character.1003"
                        | "character.1004"
                        | "character.1213"
                        | "character.1224"
                        | "character.1313"
                        | "character.1408"
                        | "character.1413"
                        | "character.1414"
                        | "character.1506"
                        | "character.8001"
                        | "character.8003"
                        | "character.8005"
                        | "character.8007"
                        | "character.8009"
                )
            )
        };
        if is_express(actor)
            && battle
                .allies()
                .any(|other| other != actor && is_express(other))
        {
            battle.units[actor].equipment_state.starfall_active = true;
        }
    }
    if eq.has_set("set.329", 2) && battle.plan.units[actor].elation_bp >= 4_000 {
        battle.advance(actor, 4_000);
    }
}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, _action: Action) {
    if battle.plan.units[actor].equipment.has_set("set.305", 2) {
        battle.units[actor].equipment_state.first_attack_done = true;
    }
    if battle.plan.units[actor].equipment.has_set("set.324", 2) && battle.attack_sp_spent >= 3 {
        let turn = battle.units[actor].normal_turns;
        battle.units[actor].equipment_state.livestream_expires_turn = turn.saturating_add(3);
    }
}

pub(super) fn on_hit_dealt(battle: &mut Battle<'_>, owner: usize, target: usize) {
    if battle.plan.units[owner].equipment.has_set("set.316", 2)
        && battle.has_weakness(target, Element::Fire)
    {
        let turn = battle.units[owner].normal_turns;
        battle.units[owner].equipment_state.kalpagni_expires_turn = turn.saturating_add(1);
    }
}

pub(super) fn on_follow_up(battle: &mut Battle<'_>, owner: usize) {
    for ally in battle.allies() {
        if battle.units[ally].hp > 0 && battle.plan.units[ally].equipment.has_set("set.315", 2) {
            let stacks = &mut battle.units[ally].equipment_state.duran_stacks;
            *stacks = (*stacks + 1).min(5);
        }
    }
    if battle.plan.units[owner].equipment.has_set("set.326", 2) {
        battle.apply_ally_buff_with_id(
            owner,
            owner,
            AllyBuffKind::AttackPercent,
            2_400,
            2,
            Some("set.326"),
        );
    }
}

pub(super) fn on_enemy_defeated(battle: &mut Battle<'_>) {
    for ally in battle.allies() {
        if battle.units[ally].hp == 0 {
            continue;
        }
        let eq = &battle.plan.units[ally].equipment;
        if eq.has_set("set.313", 2) {
            let stacks = &mut battle.units[ally].equipment_state.sigonia_stacks;
            *stacks = (*stacks + 1).min(10);
        }
        if eq.has_set("set.326", 2) {
            battle.units[ally]
                .equipment_state
                .city_of_stars_defeat_active = true;
        }
    }
}

pub(super) fn speed_bonus_bp(battle: &Battle<'_>, _actor: usize) -> u32 {
    let any_amphoreus = battle.allies().any(|owner| {
        battle.units[owner].hp > 0
            && battle.plan.units[owner].equipment.has_set("set.323", 2)
            && has_active_memosprite(battle, owner)
    });
    if any_amphoreus { 800 } else { 0 }
}

pub(super) fn add_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    add_team_offense_buffs(battle, bonuses, source, context);
    if context.actor == source {
        add_self_offense_buffs(battle, bonuses, source, context);
    }
}

fn add_team_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    let unit = &battle.plan.units[source];
    let eq = &unit.equipment;
    let state = &battle.units[source].equipment_state;
    let speed = unit_speed_points(battle, source);
    let is_self_or_memo = belongs_to_owner(battle, source, context.actor);

    if eq.has_set("set.302", 2) && speed >= 120 {
        bonuses.attack_bp = bonuses.attack_bp.saturating_add(800);
    }
    if eq.has_set("set.310", 2) && unit.stats.effect_resistance_bp >= 3_000 {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(1_000);
    }
    if eq.has_set("set.312", 2)
        && context.actor != source
        && unit.combat_type.map(|t| t.element)
            == battle.plan.units[context.actor]
                .combat_type
                .map(|t| t.element)
    {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_000);
    }
    if eq.has_set("set.317", 2) && source != 0 && context.actor == 0 {
        bonuses.attack_bp = bonuses.attack_bp.saturating_add(1_200);
    }
    if eq.has_set("set.326", 2) && state.city_of_stars_defeat_active {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(1_200);
    }
    if eq.has_set("set.330", 2) && speed >= 145 {
        bonuses.break_effect_bp = bonuses.break_effect_bp.saturating_add(1_800);
    }

    if is_self_or_memo {
        if eq.has_set("set.319", 2) && unit.stats.hp >= 5_000 {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(2_800);
        }
        if eq.has_set("set.321", 2) {
            let active_allies = battle
                .allies()
                .filter(|&u| battle.units[u].hp > 0 && !battle.units[u].departed)
                .count()
                + battle
                    .allies()
                    .filter(|&u| has_active_memosprite(battle, u))
                    .count();
            if active_allies > 4 {
                let extra = (active_allies - 4).min(4) as u32;
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(extra * 900);
            } else if active_allies < 4 {
                let missing = (4 - active_allies).min(3) as u32;
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(missing * 1_200);
            }
        }
    }
}

fn add_self_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    let unit = &battle.plan.units[source];
    let eq = &unit.equipment;
    let state = &battle.units[source].equipment_state;
    let turn = battle.units[source].normal_turns;
    let speed = unit_speed_points(battle, source);

    if eq.has_set("set.301", 2) && speed >= 120 {
        bonuses.attack_bp = bonuses.attack_bp.saturating_add(1_200);
    }
    if eq.has_set("set.303", 2) {
        let atk = (unit.stats.effect_hit_rate_bp / 4).min(2_500);
        bonuses.attack_bp = bonuses.attack_bp.saturating_add(atk);
    }
    if eq.has_set("set.304", 2) && unit.stats.effect_hit_rate_bp >= 5_000 {
        bonuses.defense_bp = bonuses.defense_bp.saturating_add(1_500);
    }
    if eq.has_set("set.305", 2) && !state.first_attack_done && unit.stats.crit_damage_bp >= 12_000 {
        bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(6_000);
    }
    if eq.has_set("set.306", 2)
        && (context.ultimate || context.follow_up)
        && unit.stats.crit_rate_bp.saturating_add(bonuses.crit_rate_bp) >= 5_000
    {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_500);
    }
    if eq.has_set("set.307", 2) && speed >= 145 {
        bonuses.break_effect_bp = bonuses.break_effect_bp.saturating_add(2_000);
    }
    if eq.has_set("set.309", 2)
        && (context.direct_skill
            || (context.kind == DamageKind::Direct && battle.action == Some(Action::Basic)))
        && unit.stats.crit_rate_bp.saturating_add(bonuses.crit_rate_bp) >= 7_000
    {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(2_000);
    }
    if eq.has_set("set.311", 2) {
        if speed >= 160 {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_800);
        } else if speed >= 135 {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_200);
        }
    }
    if eq.has_set("set.313", 2) && state.sigonia_stacks > 0 {
        bonuses.crit_damage_bp = bonuses
            .crit_damage_bp
            .saturating_add(u32::from(state.sigonia_stacks) * 400);
    }
    if eq.has_set("set.314", 2) && state.izumo_active {
        bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(1_200);
    }
    if eq.has_set("set.315", 2) && state.duran_stacks > 0 {
        if context.follow_up {
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(u32::from(state.duran_stacks) * 500);
        }
        if state.duran_stacks >= 5 {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(2_500);
        }
    }
    if eq.has_set("set.316", 2) && turn < state.kalpagni_expires_turn {
        bonuses.break_effect_bp = bonuses.break_effect_bp.saturating_add(4_000);
    }
    if eq.has_set("set.318", 2)
        && (battle.units[source].summon_turn.is_some() || has_active_memosprite(battle, source))
    {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(3_200);
    }
    if eq.has_set("set.322", 2) && context.kind == DamageKind::DamageOverTime {
        if unit.stats.attack >= 3_600 {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(2_400);
        } else if unit.stats.attack >= 2_400 {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_200);
        }
    }
    if eq.has_set("set.324", 2) && turn < state.livestream_expires_turn {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(3_200);
    }
    if eq.has_set("set.325", 2) {
        let elation = unit.elation_bp.saturating_add(bonuses.elation_bp);
        if elation >= 8_000 {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(3_200);
        } else if elation >= 4_000 {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(2_000);
        }
    }
    if eq.has_set("set.327", 2) && state.starfall_active {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(3_200);
    }
    if eq.has_set("set.328", 2) {
        let max_energy = unit.kit.max_energy_milli() / 1_000;
        if max_energy >= 200 {
            let dmg = ((max_energy - 200) * 20).min(3_200);
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(dmg);
        }
    }
}
