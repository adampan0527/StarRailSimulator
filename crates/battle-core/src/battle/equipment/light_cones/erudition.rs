//! Combat trigger effects for all 22 Erudition light cones.

use crate::{Action, DamageKind, fixture::Element};

use super::super::super::{
    Battle,
    combat_status::DebuffKind,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext},
};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21013" => {
            battle.gain_energy(actor, actor, cone.param_u32(1) * 1_000);
        }
        "cone.23028" => {
            battle.units[actor].equipment_state.lc_buff_expires_turn = cone.param_u32(6);
        }
        "cone.23033" => {
            battle.gain_energy(actor, actor, (cone.param(1) * 1_000.0).round() as u32);
        }
        _ => {}
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23041" {
        battle.gain_energy(actor, actor, cone.param_u32(4) * 1_000);
    }
}

pub(super) fn before_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.20020" if action.is_ultimate() => {
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::AttackPercent,
                cone.param_bp(0),
                cone.param_u32(1),
                Some("cone.20020"),
            );
        }
        "cone.23037" if action.is_ultimate() => {
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn =
                turn.saturating_add(cone.param_u32(4));
        }
        _ => {}
    }
}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.20013" if matches!(action, Action::Skill | Action::EnhancedSkill) => {
            let turn = battle.units[actor].normal_turns;
            if battle.units[actor].equipment_state.lc_cooldown_turn != turn + 1 {
                battle.units[actor].equipment_state.lc_cooldown_turn = turn + 1;
                battle.gain_energy(actor, actor, cone.param_u32(0) * 1_000);
            }
        }
        "cone.21040" => {
            if let Some(el) = battle.plan.units[actor].combat_type.map(|t| t.element) {
                let matching = battle
                    .attack_targets
                    .iter()
                    .filter(|&&e| battle.has_weakness(e, el))
                    .count();
                if matching >= 2 {
                    battle.apply_ally_buff_with_id(
                        actor,
                        actor,
                        AllyBuffKind::CritDamage,
                        cone.param_bp(1),
                        cone.param_u32(2),
                        Some("cone.21040"),
                    );
                }
            }
        }
        "cone.21045" if action.is_ultimate() => {
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::SpeedPercent,
                cone.param_bp(1),
                cone.param_u32(2),
                Some("cone.21045"),
            );
        }
        "cone.23010"
            if matches!(action, Action::Skill | Action::EnhancedSkill) || action.is_ultimate() =>
        {
            battle.units[actor].equipment_state.lc_flag = true;
        }
        "cone.23028" if action == Action::Basic => {
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn =
                turn.saturating_add(cone.param_u32(6));
        }
        "cone.23033" => {
            if action.is_ultimate() {
                battle.units[actor].equipment_state.lc_flag = true;
                battle.units[actor].equipment_state.lc_stacks = 0;
            } else if action == Action::Basic && battle.units[actor].equipment_state.lc_flag {
                battle.units[actor].equipment_state.lc_stacks += 1;
                if battle.units[actor].equipment_state.lc_stacks >= 2 {
                    battle.units[actor].equipment_state.lc_flag = false;
                    battle.units[actor].equipment_state.lc_stacks = 0;
                    battle.advance(actor, cone.param_bp(2) as u16);
                }
            }
        }
        "cone.23037" if action.is_ultimate() => {
            let max_e = battle.plan.units[actor].kit.max_energy_milli();
            if max_e >= cone.param_u32(2) * 1_000 {
                battle.restore_skill_points(actor, 1);
            }
        }
        "cone.23060" if action == Action::AssistSkill => {
            battle.gain_energy(actor, actor, cone.param_u32(1) * 1_000);
            let max_s = cone.param_u8(2);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn = turn.saturating_add(2);
        }
        "cone.24004" => {
            let hits = battle.attack_targets.len().min(5) as u8;
            battle.units[actor].equipment_state.lc_stacks = hits;
            if hits >= cone.param_u8(2) {
                battle.apply_ally_buff_with_id(
                    actor,
                    actor,
                    AllyBuffKind::SpeedPercent,
                    cone.param_bp(3),
                    cone.param_u32(4),
                    Some("cone.24004"),
                );
            }
        }
        _ => {}
    }
}

pub(super) fn on_hit_dealt(
    battle: &mut Battle<'_>,
    owner: usize,
    target: usize,
    _kind: DamageKind,
) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23041" {
        battle.apply_debuff(
            owner,
            target,
            DebuffKind::DefenseDown,
            cone.param_bp(1),
            cone.param_u32(3),
        );
    }
}

pub(super) fn on_follow_up(battle: &mut Battle<'_>, owner: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.as_ref() else {
        return;
    };
    if cone.cone_id == "cone.23010" && battle.units[owner].equipment_state.lc_flag {
        battle.units[owner].equipment_state.lc_stacks = 1;
        battle.units[owner].equipment_state.lc_flag = false;
    }
}

pub(super) fn on_weakness_break(battle: &mut Battle<'_>, owner: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.as_ref() else {
        return;
    };
    if cone.cone_id == "cone.23000" {
        let turn = battle.units[owner].normal_turns;
        battle.units[owner].equipment_state.lc_buff_expires_turn = turn.saturating_add(1);
    }
}

pub(super) fn on_enemy_defeated(battle: &mut Battle<'_>, killer: usize) {
    let Some(cone) = battle.plan.units[killer].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21020" => {
            battle.apply_ally_buff_with_id(
                killer,
                killer,
                AllyBuffKind::CritDamage,
                cone.param_bp(1),
                cone.param_u32(2),
                Some("cone.21020"),
            );
        }
        "cone.21027" => {
            let max_s = cone.param_u8(2);
            let s = &mut battle.units[killer].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        _ => {}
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

    if cone.cone_id == "cone.23061" && turn < state.lc_buff_expires_turn {
        bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(4));
        if context.actor == source && context.direct_skill {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
    }
    if context.actor != source {
        return;
    }
    if cone.cone_id.starts_with("cone.23") || cone.cone_id.starts_with("cone.24") {
        add_five_star_offense_buffs(battle, bonuses, source, context);
        return;
    }

    match cone.cone_id.as_str() {
        "cone.20006" | "cone.21013" if context.ultimate => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(0));
        }
        "cone.21006" if context.follow_up => {
            let mut dmg = cone.param_bp(0);
            if let Some(enemy) = context.enemy {
                let (hp, max_hp) = battle.hp(enemy);
                if u64::from(hp) * 10_000 <= u64::from(max_hp.max(1)) * u64::from(cone.param_bp(1))
                {
                    dmg = dmg.saturating_add(cone.param_bp(2));
                }
            }
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(dmg);
        }
        "cone.21027" if state.lc_stacks > 0 => {
            bonuses.attack_bp = bonuses
                .attack_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(1));
        }
        "cone.21034" => {
            let max_e =
                (battle.plan.units[source].kit.max_energy_milli() / 1_000).min(cone.param_u32(1));
            let dmg = (f64::from(max_e) * cone.param(0) * 10_000.0).round() as u32;
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(dmg);
        }
        "cone.21060" if context.ultimate || context.follow_up => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.22004" => {
            if let Some(enemy) = context.enemy {
                let count = Element::ALL
                    .iter()
                    .filter(|&&el| battle.has_weakness(enemy, el))
                    .count()
                    .min(7) as u32;
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(count * cone.param_bp(1));
            }
        }
        _ => {}
    }
}

fn add_five_star_offense_buffs(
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
        "cone.23000" => {
            let enemies = battle
                .enemies()
                .filter(|&e| battle.units[e].hp > 0)
                .count()
                .min(5) as u32;
            bonuses.attack_bp = bonuses.attack_bp.saturating_add(enemies * cone.param_bp(1));
            if turn < state.lc_buff_expires_turn {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(0));
            }
        }
        "cone.23010" => {
            if context.direct_skill || context.ultimate {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
            }
            if context.follow_up && (state.lc_flag || state.lc_stacks > 0) {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.23018" if context.ultimate => {
            let max_e =
                (battle.plan.units[source].kit.max_energy_milli() / 1_000).min(cone.param_u32(2));
            let dmg = (f64::from(max_e) * cone.param(1) * 10_000.0).round() as u32;
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(dmg);
        }
        "cone.23028" => {
            if context.follow_up {
                let cd = battle.plan.units[source]
                    .stats
                    .crit_damage_bp
                    .saturating_add(bonuses.crit_damage_bp);
                let threshold = cone.param_bp(1);
                let step = cone.param_bp(2).max(1);
                let stacks = (cd.saturating_sub(threshold) / step).min(cone.param_u32(4));
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(stacks * cone.param_bp(3));
            }
            if (context.ultimate || context.follow_up) && turn < state.lc_buff_expires_turn {
                bonuses.defense_ignore_bp =
                    bonuses.defense_ignore_bp.saturating_add(cone.param_bp(5));
            }
        }
        "cone.23037"
            if (context.direct_skill || context.ultimate) && turn < state.lc_buff_expires_turn =>
        {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(3));
        }
        "cone.23041" => {
            if let Some(enemy) = context.enemy
                && battle.units[enemy].debuffs.iter().any(|d| {
                    d.source == source && matches!(d.kind, DebuffKind::ImplantedWeakness(_))
                })
            {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.23060" => {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(6));
            if turn < state.lc_buff_expires_turn && state.lc_stacks > 0 {
                if battle.action == Some(Action::AssistSkill) {
                    bonuses.damage_bp = bonuses
                        .damage_bp
                        .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(3));
                }
                if context.ultimate && state.lc_stacks >= cone.param_u8(4) {
                    bonuses.damage_bp = bonuses
                        .damage_bp
                        .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(5));
                }
            }
        }
        "cone.24004" if state.lc_stacks > 0 => {
            bonuses.attack_bp = bonuses
                .attack_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(1));
        }
        _ => {}
    }
}
