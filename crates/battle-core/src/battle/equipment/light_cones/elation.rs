//! Combat trigger effects for all 15 Elation light cones.

use crate::{Action, DamageKind, fixture::Target};

use super::super::super::{
    Battle, CombatPath,
    combat_status::DebuffKind,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext, percentage_of},
};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.23054" => {
            battle.gain_energy(actor, actor, cone.param_u32(5) * 1_000);
            battle.units[actor].equipment_state.lc_buff_expires_turn = cone.param_u32(3);
        }
        "cone.23057" => {
            battle.units[actor].equipment_state.lc_flag = true;
        }
        "cone.23064" => {
            battle.restore_skill_points(actor, 1);
        }
        _ => {}
    }
}

pub(super) fn before_action(
    battle: &mut Battle<'_>,
    actor: usize,
    action: Action,
    primary_target: Option<usize>,
    target_mode: Target,
) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    let is_ult = action.is_ultimate();
    let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
    let targets_ally = matches!(
        target_mode,
        Target::Ally | Target::OtherAlly | Target::AllAllies | Target::SelfOnly
    );

    match cone.cone_id.as_str() {
        "cone.23054" if is_ult && targets_ally => {
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn =
                turn.saturating_add(cone.param_u32(3));
        }
        "cone.23057"
            if is_ult
                && matches!(target_mode, Target::SelfOnly)
                && battle.units[actor].equipment_state.lc_flag =>
        {
            battle.units[actor].equipment_state.lc_flag = false;
            battle.units[actor].equipment_state.lc_stacks = 0;
            battle.standalone_punchline = battle
                .standalone_punchline
                .saturating_add(cone.param_u32(2));
        }
        "cone.23065"
            if is_skill
                && matches!(target_mode, Target::OtherAlly | Target::Ally)
                && primary_target != Some(actor) =>
        {
            let turn = battle.units[actor].normal_turns;
            if turn >= battle.units[actor].equipment_state.lc_cooldown_turn {
                battle.units[actor].equipment_state.lc_cooldown_turn =
                    turn.saturating_add(cone.param_u32(2) + 1);
                battle.standalone_punchline = battle
                    .standalone_punchline
                    .saturating_add(cone.param_u32(1));
            }
            battle.units[actor].equipment_state.lc_flag = true;
        }
        _ => {}
    }
}

pub(super) fn after_action(
    battle: &mut Battle<'_>,
    actor: usize,
    action: Action,
    primary_target: Option<usize>,
    target_mode: Target,
) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    let is_elation = action == Action::ElationSkill;
    let is_ult = action.is_ultimate();
    let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
    let single_ally = matches!(target_mode, Target::Ally | Target::OtherAlly)
        .then_some(primary_target)
        .flatten()
        .filter(|&t| t < battle.plan.ally_count);

    match cone.cone_id.as_str() {
        "cone.21064" if is_elation => {
            let vuln = cone.param_bp(1);
            let dur = cone.param_u32(2);
            for enemy in battle.enemies() {
                battle.apply_debuff(actor, enemy, DebuffKind::Vulnerability, vuln, dur);
            }
        }
        "cone.21065" if is_elation => {
            let max_s = cone.param_u8(2);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        "cone.22007" if is_ult => {
            let el = cone.param_bp(1);
            let dur = cone.param_u32(2);
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    actor,
                    ally,
                    AllyBuffKind::Elation,
                    el,
                    dur,
                    Some("cone.22007"),
                );
            }
        }
        "cone.23053" if battle.attack_sp_spent > 0 => {
            let max_s = cone.param_u8(4);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + battle.attack_sp_spent).min(max_s);
            if battle.attack_sp_spent >= cone.param_u8(6) {
                battle.units[actor].equipment_state.lc_flag = true;
            }
        }
        "cone.23055" if is_elation => {
            let vuln = cone.param_bp(3);
            let dur = cone.param_u32(2);
            for enemy in battle.enemies() {
                battle.apply_debuff(actor, enemy, DebuffKind::Vulnerability, vuln, dur);
            }
            battle.gain_energy(actor, actor, cone.param_u32(1) * 1_000);
            let heal = percentage_of(battle.plan.units[actor].stats.defense, cone.param_bp(4));
            for ally in battle.allies() {
                battle.heal_unit(actor, ally, heal);
            }
        }
        "cone.23057" if action == Action::Basic && !battle.units[actor].equipment_state.lc_flag => {
            battle.units[actor].equipment_state.lc_stacks += 1;
            if battle.units[actor].equipment_state.lc_stacks >= cone.param_u8(3).max(1) {
                battle.units[actor].equipment_state.lc_flag = true;
                battle.units[actor].equipment_state.lc_stacks = 0;
            }
        }
        "cone.23058" if is_elation => {
            let vuln = cone.param_bp(1);
            let dur = cone.param_u32(2);
            for enemy in battle.enemies() {
                battle.apply_debuff(actor, enemy, DebuffKind::Vulnerability, vuln, dur);
            }
        }
        "cone.23064" if is_elation => {
            battle.units[actor].equipment_state.lc_flag = true;
            battle.units[actor].equipment_state.lc_stacks += 1;
            if battle.units[actor].equipment_state.lc_stacks >= cone.param_u8(3).max(1) {
                battle.units[actor].equipment_state.lc_stacks = 0;
                battle.restore_skill_points(actor, 1);
            }
        }
        "cone.24006"
            if (is_skill || is_ult)
                && let Some(target) = single_ally =>
        {
            battle.apply_ally_buff_with_id(
                actor,
                target,
                AllyBuffKind::Elation,
                cone.param_bp(1),
                cone.param_u32(2),
                Some("cone.24006"),
            );
        }
        _ => {}
    }
}

pub(super) fn speed_bonus_bp(battle: &Battle<'_>, actor: usize) -> u32 {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.as_ref() else {
        return 0;
    };
    if cone.cone_id == "cone.23064" && battle.units[actor].equipment_state.lc_flag {
        cone.param_bp(1)
    } else {
        0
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

    match cone.cone_id.as_str() {
        "cone.23053" => {
            if state.lc_flag {
                bonuses.elation_bp = bonuses.elation_bp.saturating_add(cone.param_bp(3));
            }
            if context.actor == source && context.kind == DamageKind::Elation && state.lc_stacks > 0
            {
                bonuses.defense_ignore_bp = bonuses
                    .defense_ignore_bp
                    .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(5));
            }
        }
        "cone.23054" if turn < state.lc_buff_expires_turn => {
            bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(cone.param_bp(1));
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(2));
        }
        "cone.23065" if state.lc_flag => {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(3));
        }
        _ => {}
    }

    if context.actor != source {
        return;
    }

    match cone.cone_id.as_str() {
        "cone.20023" if battle.aha.is_some() => {
            bonuses.elation_bp = bonuses.elation_bp.saturating_add(cone.param_bp(0));
        }
        "cone.20024" if battle.standalone_punchline >= cone.param_u32(0) => {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.21065" if state.lc_stacks > 0 => {
            bonuses.elation_bp = bonuses
                .elation_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(1));
        }
        "cone.21066" if context.kind == DamageKind::Elation => {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(1));
        }
        "cone.22009" => {
            let elation_allies = battle
                .allies()
                .filter(|&a| {
                    battle.plan.units[a].combat_type.map(|t| t.path) == Some(CombatPath::Elation)
                })
                .count() as u32;
            bonuses.crit_damage_bp = bonuses
                .crit_damage_bp
                .saturating_add(elation_allies * cone.param_bp(0));
            if battle.aha.is_some() {
                bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(1));
            }
        }
        "cone.23057" if context.kind == DamageKind::Elation => {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(1));
        }
        "cone.23064" if state.lc_flag => {
            bonuses.elation_bp = bonuses.elation_bp.saturating_add(cone.param_bp(2));
        }
        _ => {}
    }
}
