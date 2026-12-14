//! Combat trigger effects for all 15 Remembrance light cones.

use crate::{Action, DamageKind};

use super::super::super::{
    Battle,
    combat_status::DebuffKind,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext, percentage_of},
};

fn belongs_to(battle: &Battle<'_>, owner: usize, unit: usize) -> bool {
    unit == owner || battle.memosprite_owner(unit) == Some(owner)
}

fn has_memosprite(battle: &Battle<'_>, owner: usize) -> bool {
    battle
        .memosprite(owner)
        .is_some_and(|s| battle.units[s].hp > 0 && !battle.units[s].departed)
}

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23063" {
        battle.advance(actor, cone.param_bp(1) as u16);
        battle.units[actor].equipment_state.lc_buff_expires_turn = cone.param_u32(3);
    }
}

pub(super) fn before_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23042" {
        let ratio = cone.param_bp(1);
        for ally in battle.allies() {
            let hp = battle.units[ally].hp;
            let loss = percentage_of(hp, ratio).min(hp.saturating_sub(1));
            battle.units[ally].hp = hp - loss;
        }
    }
    if cone.cone_id == "cone.23040" && action.is_ultimate() {
        battle.units[actor].equipment_state.lc_flag = false;
    }
}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.20021"
            if !battle.units[actor].equipment_state.lc_flag && has_memosprite(battle, actor) =>
        {
            battle.units[actor].equipment_state.lc_flag = true;
            battle.restore_skill_points(actor, cone.param_u8(0));
            battle.gain_energy(actor, actor, cone.param_u32(1) * 1_000);
        }
        "cone.21051" if action.is_ultimate() => {
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn =
                turn.saturating_add(cone.param_u32(2));
        }
        "cone.23063" if action.is_ultimate() => {
            battle.restore_skill_points(actor, 1);
        }
        "cone.24005" if matches!(action, Action::Skill | Action::EnhancedSkill) => {
            let dmg = cone.param_bp(1);
            let dur = cone.param_u32(2);
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    actor,
                    ally,
                    AllyBuffKind::Damage,
                    dmg,
                    dur,
                    Some("cone.24005"),
                );
            }
        }
        _ => {}
    }
}

pub(super) fn on_hit_dealt(battle: &mut Battle<'_>, owner: usize, actor: usize, _target: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    let is_memo = battle.memosprite_owner(actor) == Some(owner);
    match cone.cone_id.as_str() {
        "cone.20022" if is_memo => {
            let max_s = cone.param_u8(1);
            let s = &mut battle.units[owner].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        "cone.21050" if is_memo => {
            let dmg = cone.param_bp(1);
            let dur = cone.param_u32(2);
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    owner,
                    ally,
                    AllyBuffKind::Damage,
                    dmg,
                    dur,
                    Some("cone.21050"),
                );
            }
        }
        "cone.23036" => {
            let max_s = cone.param_u8(1);
            let s = &mut battle.units[owner].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        "cone.23042" if is_memo => {
            let vuln = cone.param_bp(3);
            let dur = cone.param_u32(4);
            for enemy in battle.enemies() {
                battle.apply_debuff(owner, enemy, DebuffKind::Vulnerability, vuln, dur);
            }
        }
        "cone.23049" if is_memo => {
            battle.units[owner].equipment_state.lc_flag = true;
        }
        "cone.23052" if is_memo => {
            battle.units[owner].equipment_state.lc_flag = true;
            let vuln = cone.param_bp(2);
            for enemy in battle.enemies() {
                battle.apply_debuff(owner, enemy, DebuffKind::Vulnerability, vuln, 99);
            }
        }
        _ => {}
    }
}

pub(super) fn on_ally_hit(battle: &mut Battle<'_>, target: usize) {
    let Some(cone) = battle.plan.units[target].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23040" {
        let turn = battle.units[target].normal_turns;
        battle.units[target].equipment_state.lc_buff_expires_turn =
            turn.saturating_add(cone.param_u32(2));
    }
}

pub(super) fn add_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    let Some(cone) = battle.plan.units[source].equipment.light_cone.as_ref() else {
        return;
    };
    let state = &battle.units[source].equipment_state;
    let turn = battle.units[source].normal_turns;
    let is_owner_or_memo = belongs_to(battle, source, context.actor);
    let is_memo = battle.memosprite_owner(context.actor) == Some(source);
    let is_basic = context.kind == DamageKind::Direct && battle.action == Some(Action::Basic);

    match cone.cone_id.as_str() {
        "cone.20022"
            if is_owner_or_memo && has_memosprite(battle, source) && state.lc_stacks > 0 =>
        {
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(0));
        }
        "cone.21051" if is_owner_or_memo && is_basic && turn < state.lc_buff_expires_turn => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.21052" if is_owner_or_memo && has_memosprite(battle, source) => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.21057" if is_memo => {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.22006"
            if battle.plan.units[source].official_form.as_deref() == Some("character.8007") =>
        {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
            if context.actor == source && is_basic {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.23036" if is_owner_or_memo && state.lc_stacks > 0 => {
            bonuses.crit_damage_bp = bonuses
                .crit_damage_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(3));
            if is_basic && state.lc_stacks >= cone.param_u8(1) {
                bonuses.damage_bp = bonuses
                    .damage_bp
                    .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(2));
            }
        }
        "cone.23040" if is_owner_or_memo && turn < state.lc_buff_expires_turn => {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(1));
        }
        "cone.23049" if state.lc_flag => {
            if context.summon {
                bonuses.defense_ignore_bp =
                    bonuses.defense_ignore_bp.saturating_add(cone.param_bp(1));
            }
            if is_owner_or_memo {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.23052" if state.lc_flag => {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(1));
        }
        _ => {}
    }
}
