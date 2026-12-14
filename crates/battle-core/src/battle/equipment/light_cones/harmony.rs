//! Combat trigger effects for all 20 Harmony light cones.

use crate::{Action, DamageKind, fixture::Target};

use super::super::super::{
    Battle,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext},
};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.20019" => {
            let flat = cone.param_u32(0) * 1_000_000;
            let dur = cone.param_u32(1);
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    actor,
                    ally,
                    AllyBuffKind::SpeedFlat,
                    flat,
                    dur,
                    Some("cone.20019"),
                );
            }
        }
        "cone.21032" => {
            let pick = (battle.rng.below(3) as u8) + 1;
            battle.units[actor].equipment_state.lc_stacks = pick;
        }
        "cone.23019" => {
            let energy = (cone.param(4) * 1_000.0).round() as u32;
            for ally in battle.allies() {
                battle.gain_energy(actor, ally, energy);
            }
        }
        "cone.23021" => {
            battle.units[actor].equipment_state.lc_buff_expires_turn = cone.param_u32(5);
        }
        "cone.23038" => {
            battle.gain_energy(actor, actor, cone.param_u32(4) * 1_000);
            battle.units[actor].equipment_state.lc_buff_expires_turn = cone.param_u32(5);
        }
        _ => {}
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.as_ref() else {
        return;
    };
    if cone.cone_id == "cone.21032" {
        let prev = battle.units[actor].equipment_state.lc_stacks;
        let mut next = (battle.rng.below(3) as u8) + 1;
        if next == prev {
            next = (next % 3) + 1;
        }
        battle.units[actor].equipment_state.lc_stacks = next;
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
    let single_ally = matches!(target_mode, Target::Ally | Target::OtherAlly)
        .then_some(primary_target)
        .flatten()
        .filter(|&t| t < battle.plan.ally_count);

    match cone.cone_id.as_str() {
        "cone.23003" if is_ult && targets_ally => {
            battle.units[actor].equipment_state.lc_stacks += 1;
            if battle.units[actor].equipment_state.lc_stacks >= 2 {
                battle.units[actor].equipment_state.lc_stacks = 0;
                battle.restore_skill_points(actor, 1);
            }
        }
        "cone.23026" if is_ult => {
            battle.units[actor].equipment_state.lc_stacks = 0;
            let dur = cone.param_u32(4);
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::AttackPercent,
                cone.param_bp(3),
                dur,
                Some("cone.23026.atk"),
            );
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    actor,
                    ally,
                    AllyBuffKind::Damage,
                    cone.param_bp(2),
                    dur,
                    Some("cone.23026.dmg"),
                );
            }
        }
        "cone.23034"
            if (is_skill || is_ult)
                && let Some(target) = single_ally =>
        {
            battle.gain_energy(actor, actor, (cone.param(0) * 1_000.0).round() as u32);
            let max_s = cone.param_u8(2);
            let dur = cone.param_u32(3);
            let s = &mut battle.units[target].equipment_state.lc_secondary_stacks;
            *s = (*s + 1).min(max_s);
            let dmg = u32::from(*s) * cone.param_bp(1);
            battle.apply_ally_buff_with_id(
                actor,
                target,
                AllyBuffKind::Damage,
                dmg,
                dur,
                Some("cone.23034"),
            );
            battle.units[actor].equipment_state.lc_stacks += 1;
            if battle.units[actor].equipment_state.lc_stacks >= cone.param_u8(4).max(1) {
                battle.units[actor].equipment_state.lc_stacks = 0;
                battle.restore_skill_points(actor, 1);
            }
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
    let is_ult = action.is_ultimate();
    let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
    let single_ally = matches!(target_mode, Target::Ally | Target::OtherAlly)
        .then_some(primary_target)
        .flatten()
        .filter(|&t| t < battle.plan.ally_count);

    match cone.cone_id.as_str() {
        "cone.21018" if is_ult => {
            let adv = cone.param_bp(0) as u16;
            for ally in battle.allies() {
                battle.advance(ally, adv);
            }
        }
        "cone.21025" | "cone.23003" if is_skill => {
            let dmg = if cone.cone_id == "cone.21025" {
                cone.param_bp(0)
            } else {
                cone.param_bp(1)
            };
            let dur = if cone.cone_id == "cone.21025" {
                cone.param_u32(1)
            } else {
                cone.param_u32(2)
            };
            if let Some(target) = single_ally.filter(|&t| t != actor).or_else(|| {
                battle
                    .allies()
                    .filter(|&a| a != actor && battle.units[a].hp > 0)
                    .min_by_key(|&a| battle.units[a].gauge_quanta)
            }) {
                battle.apply_ally_buff_with_id(
                    actor,
                    target,
                    AllyBuffKind::Damage,
                    dmg,
                    dur,
                    Some("cone.next_dmg"),
                );
            }
        }
        "cone.21036" => {
            battle.units[actor].equipment_state.lc_stacks = match action {
                Action::Basic => 1,
                Action::Skill | Action::EnhancedSkill => 2,
                Action::Ultimate | Action::EnhancedUltimate => 3,
                _ => battle.units[actor].equipment_state.lc_stacks,
            };
        }
        "cone.22002" if is_ult => {
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::Damage,
                cone.param_bp(1),
                cone.param_u32(2),
                Some("cone.22002"),
            );
        }
        "cone.22005" if is_skill => {
            let max_s = cone.param_u8(2);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        "cone.23019" if is_ult => {
            let dur = cone.param_u32(2);
            let dmg = cone.param_bp(1);
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    actor,
                    ally,
                    AllyBuffKind::Damage,
                    dmg,
                    dur,
                    Some("cone.23019"),
                );
            }
            if battle.plan.units[actor].stats.break_effect_bp >= cone.param_bp(3) {
                battle.restore_skill_points(actor, 1);
            }
        }
        "cone.23021" if action == Action::Basic => {
            battle.units[actor].equipment_state.lc_stacks += 1;
            if battle.units[actor].equipment_state.lc_stacks >= cone.param_u8(3).max(1) {
                battle.units[actor].equipment_state.lc_stacks = 0;
                let turn = battle.units[actor].normal_turns;
                battle.units[actor].equipment_state.lc_buff_expires_turn =
                    turn.saturating_add(cone.param_u32(2));
            }
        }
        "cone.23048" => {
            if is_ult {
                battle.restore_skill_points(actor, cone.param_u8(2));
            }
            if is_skill && let Some(target) = single_ally {
                battle.apply_ally_buff_with_id(
                    actor,
                    target,
                    AllyBuffKind::Damage,
                    cone.param_bp(3),
                    cone.param_u32(4),
                    Some("cone.23048"),
                );
            }
        }
        _ => {}
    }
}

pub(super) fn on_hit_dealt(battle: &mut Battle<'_>, owner: usize, _origin: Option<Action>) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if matches!(cone.cone_id.as_str(), "cone.20012" | "cone.21004") {
        let turn = battle.units[owner].normal_turns;
        if battle.units[owner].equipment_state.lc_cooldown_turn != turn + 1 {
            battle.units[owner].equipment_state.lc_cooldown_turn = turn + 1;
            let idx = if cone.cone_id == "cone.20012" { 0 } else { 1 };
            battle.gain_energy(owner, owner, cone.param_u32(idx) * 1_000);
        }
    }
}

pub(super) fn on_follow_up(battle: &mut Battle<'_>, owner: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23038" {
        battle.gain_energy(owner, owner, cone.param_u32(1) * 1_000);
        let turn = battle.units[owner].normal_turns;
        battle.units[owner].equipment_state.lc_buff_expires_turn =
            turn.saturating_add(cone.param_u32(2));
    }
}

pub(super) fn on_ally_hit(battle: &mut Battle<'_>, target: usize) {
    let Some(cone) = battle.plan.units[target].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.20012" {
        let turn = battle.units[target].normal_turns;
        if battle.units[target].equipment_state.lc_cooldown_turn != turn + 1 {
            battle.units[target].equipment_state.lc_cooldown_turn = turn + 1;
            battle.gain_energy(target, target, cone.param_u32(0) * 1_000);
        }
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
    let is_basic = context.kind == DamageKind::Direct && battle.action == Some(Action::Basic);

    match cone.cone_id.as_str() {
        "cone.20005" => {
            bonuses.attack_bp = bonuses.attack_bp.saturating_add(cone.param_bp(0));
        }
        "cone.21011"
            if battle.plan.units[source].combat_type.map(|t| t.element)
                == Some(context.element) =>
        {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(0));
        }
        "cone.21032" => match state.lc_stacks {
            1 => bonuses.attack_bp = bonuses.attack_bp.saturating_add(cone.param_bp(0)),
            2 => bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(1)),
            _ => {}
        },
        "cone.21036" => {
            let matches_type = match state.lc_stacks {
                1 => is_basic,
                2 => context.direct_skill,
                3 => context.ultimate,
                _ => false,
            };
            if matches_type {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(0));
            }
        }
        "cone.21046" => {
            if let Some(target_path) = battle.plan.units[context.actor].combat_type.map(|t| t.path)
            {
                let same_path_count = battle
                    .allies()
                    .filter(|&a| {
                        battle.plan.units[a].combat_type.map(|t| t.path) == Some(target_path)
                    })
                    .count();
                if same_path_count >= 2 {
                    bonuses.crit_damage_bp =
                        bonuses.crit_damage_bp.saturating_add(cone.param_bp(1));
                }
            }
        }
        "cone.21056" if context.break_damage => {
            bonuses.break_damage_bonus_bp = bonuses
                .break_damage_bonus_bp
                .saturating_add(cone.param_bp(0));
        }
        "cone.22005" if context.actor == source && state.lc_stacks > 0 => {
            bonuses.attack_bp = bonuses
                .attack_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(1));
        }
        "cone.23021" if context.actor != source && turn < state.lc_buff_expires_turn => {
            bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(cone.param_bp(4));
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.23038" if turn < state.lc_buff_expires_turn => {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(3));
        }
        _ => {}
    }
}
