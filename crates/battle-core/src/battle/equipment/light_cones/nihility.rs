//! Combat trigger effects for all 24 Nihility light cones.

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
    if cone.cone_id == "cone.23050" {
        battle.units[actor].equipment_state.lc_flag = true;
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23059" && !battle.units[actor].equipment_state.lc_flag {
        battle.units[actor].equipment_state.lc_flag = true;
        battle.gain_energy(actor, actor, cone.param_u32(1) * 1_000);
    }
}

pub(super) fn before_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.23050" if action.is_ultimate() => {
            battle.units[actor].equipment_state.lc_flag = true;
        }
        "cone.24003" if action.is_ultimate() => {
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn =
                turn.saturating_add(cone.param_u32(2));
        }
        _ => {}
    }
}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    let targets = battle.attack_targets.clone();
    match cone.cone_id.as_str() {
        "cone.21061" => {
            let chance = cone.param_bp(1);
            let vuln = cone.param_bp(2);
            let dur = cone.param_u32(3);
            for target in targets {
                if battle.roll_effect(actor, target, chance) {
                    battle.apply_debuff(actor, target, DebuffKind::Vulnerability, vuln, dur);
                }
            }
        }
        "cone.23006" => {
            let max_s = cone.param_u8(3);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        "cone.23007" => {
            let chance = cone.param_bp(1);
            let vuln = cone.param_bp(2);
            if let Some(&target) = targets.first()
                && battle.roll_effect(actor, target, chance)
            {
                battle.apply_debuff(actor, target, DebuffKind::Vulnerability, vuln, 1);
            }
        }
        "cone.23029" => {
            let chance = cone.param_bp(1);
            let base_vuln = cone.param_bp(2);
            let dur = cone.param_u32(3);
            let extra_vuln = cone.param_bp(5);
            for target in targets {
                let has_own_dot = battle.units[target]
                    .skill_dots
                    .iter()
                    .any(|d| d.source == actor)
                    || battle.units[target]
                        .break_dots
                        .iter()
                        .any(|d| d.source == actor);
                let total = if has_own_dot {
                    base_vuln.saturating_add(extra_vuln)
                } else {
                    base_vuln
                };
                if battle.roll_effect(actor, target, chance) {
                    battle.apply_debuff(actor, target, DebuffKind::Vulnerability, total, dur);
                }
            }
        }
        "cone.23043" => {
            let c1 = cone.param_bp(1);
            let d1 = cone.param_bp(2);
            let dur = cone.param_u32(3);
            let c2 = cone.param_bp(4);
            let d2 = cone.param_bp(5);
            let spd_req = u64::from(cone.param_u32(6));
            let stats = &battle.plan.units[actor].stats;
            let spd = (stats.base_speed_micros + stats.flat_speed_micros) / 1_000_000;
            for target in targets {
                if battle.roll_effect(actor, target, c1) {
                    battle.apply_debuff(actor, target, DebuffKind::DefenseDown, d1, dur);
                }
                if spd >= spd_req && battle.roll_effect(actor, target, c2) {
                    battle.apply_debuff(actor, target, DebuffKind::DefenseBug, d2, dur);
                }
            }
        }
        "cone.23059" if matches!(action, Action::Skill | Action::EnhancedSkill) => {
            let dur = cone.param_u32(2);
            let cd = cone.param_bp(3);
            for target in targets {
                battle.apply_debuff(actor, target, DebuffKind::Unnerved, cd, dur);
            }
        }
        _ => {}
    }
}

pub(super) fn on_hit_dealt(
    battle: &mut Battle<'_>,
    owner: usize,
    target: usize,
    _element: Element,
    _kind: DamageKind,
) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21015" => {
            let already = battle.units[target]
                .debuffs
                .iter()
                .any(|d| d.source == owner && d.kind == DebuffKind::DefenseDown);
            if !already && battle.roll_effect(owner, target, cone.param_bp(0)) {
                battle.apply_debuff(
                    owner,
                    target,
                    DebuffKind::DefenseDown,
                    cone.param_bp(1),
                    cone.param_u32(2),
                );
            }
        }
        "cone.21041" if !battle.units[target].debuffs.is_empty() => {
            let max_s = cone.param_u8(1);
            let s = &mut battle.units[owner].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
            let turn = battle.units[owner].normal_turns;
            battle.units[owner].equipment_state.lc_buff_expires_turn =
                turn.saturating_add(cone.param_u32(2));
        }
        "cone.22000" => {
            let has_def_down = battle.units[target]
                .debuffs
                .iter()
                .any(|d| matches!(d.kind, DebuffKind::DefenseDown | DebuffKind::DefenseBug));
            if has_def_down {
                battle.gain_energy(owner, owner, cone.param_u32(1) * 1_000);
            }
        }
        "cone.23022" => {
            let dot_count = (battle.units[target].skill_dots.len()
                + battle.units[target].break_dots.len()
                + battle.units[target].shocks.len())
            .min(usize::from(cone.param_u8(3))) as u8;
            let s = &mut battle.units[owner].equipment_state.lc_stacks;
            *s = (*s).max(dot_count);
        }
        "cone.23024" => {
            battle.units[owner].equipment_state.lc_flag = true;
        }
        "cone.23047" => {
            let own_debuffs = battle.units[target]
                .debuffs
                .iter()
                .filter(|d| d.source == owner)
                .count()
                .min(usize::from(cone.param_u8(4))) as u32;
            if own_debuffs > 0 && battle.roll_effect(owner, target, cone.param_bp(1)) {
                battle.apply_debuff(
                    owner,
                    target,
                    DebuffKind::DotVulnerability,
                    own_debuffs * cone.param_bp(3),
                    cone.param_u32(2),
                );
                let spd = cone.param_bp(5);
                let dur = cone.param_u32(6);
                for ally in battle.allies() {
                    battle.apply_ally_buff_with_id(
                        owner,
                        ally,
                        AllyBuffKind::SpeedPercent,
                        spd,
                        dur,
                        Some("cone.23047"),
                    );
                }
            }
        }
        _ => {}
    }
}

pub(super) fn on_weakness_break(battle: &mut Battle<'_>, owner: usize, target: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23035" && battle.roll_effect(owner, target, cone.param_bp(1)) {
        battle.apply_debuff(
            owner,
            target,
            DebuffKind::Vulnerability,
            cone.param_bp(2),
            cone.param_u32(3),
        );
    }
}

pub(super) fn on_enemy_defeated(battle: &mut Battle<'_>, killer: usize, target: usize) {
    let Some(cone) = battle.plan.units[killer].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.24003"
        && (battle.units[target]
            .skill_dots
            .iter()
            .any(|d| d.source == killer)
            || battle.units[target]
                .break_dots
                .iter()
                .any(|d| d.source == killer))
    {
        battle.gain_energy(killer, killer, (cone.param(3) * 1_000.0).round() as u32);
    }
}

pub(super) fn speed_bonus_bp(battle: &Battle<'_>, actor: usize) -> u32 {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.as_ref() else {
        return 0;
    };
    if cone.cone_id == "cone.23006" {
        u32::from(battle.units[actor].equipment_state.lc_stacks) * cone.param_bp(2)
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

    if cone.cone_id == "cone.23050" && context.break_damage {
        bonuses.break_damage_bonus_bp = bonuses
            .break_damage_bonus_bp
            .saturating_add(cone.param_bp(1));
    }
    if context.actor != source {
        return;
    }
    if cone.cone_id.starts_with("cone.23") || cone.cone_id.starts_with("cone.24") {
        add_five_star_offense_buffs(battle, bonuses, source, context);
        return;
    }

    match cone.cone_id.as_str() {
        "cone.20011" => {
            if let Some(enemy) = context.enemy
                && battle.units[enemy]
                    .debuffs
                    .iter()
                    .any(|d| d.kind == DebuffKind::Slow)
            {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(0));
            }
        }
        "cone.21001" => {
            if let Some(enemy) = context.enemy {
                let debuffs = (battle.units[enemy].debuffs.len()
                    + battle.units[enemy].skill_dots.len()
                    + battle.units[enemy].break_dots.len()
                    + battle.units[enemy].shocks.len())
                .min(usize::from(cone.param_u8(1))) as u32;
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(debuffs * cone.param_bp(0));
            }
        }
        "cone.21008" if context.kind == DamageKind::DamageOverTime => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.21022" => {
            if let Some(enemy) = context.enemy
                && (!battle.units[enemy].skill_dots.is_empty()
                    || !battle.units[enemy].break_dots.is_empty()
                    || !battle.units[enemy].shocks.is_empty())
            {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
            }
        }
        "cone.21041" => {
            if turn < state.lc_buff_expires_turn && state.lc_stacks > 0 {
                bonuses.damage_bp = bonuses
                    .damage_bp
                    .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(0));
            }
            if battle.plan.units[source].stats.effect_hit_rate_bp >= cone.param_bp(3) {
                bonuses.attack_bp = bonuses.attack_bp.saturating_add(cone.param_bp(4));
            }
        }
        "cone.21044" => {
            if let Some(enemy) = context.enemy
                && battle.units[enemy].debuffs.iter().any(|d| {
                    matches!(
                        d.kind,
                        DebuffKind::DefenseDown | DebuffKind::DefenseBug | DebuffKind::Slow
                    )
                })
            {
                bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(1));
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
        "cone.23004" => {
            if let Some(enemy) = context.enemy
                && !battle.units[enemy].debuffs.is_empty()
            {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(0));
            }
            if context.direct_skill {
                bonuses.attack_bp = bonuses.attack_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.23007" => {
            if let Some(enemy) = context.enemy {
                let debuffs = battle.units[enemy].debuffs.len()
                    + battle.units[enemy].skill_dots.len()
                    + battle.units[enemy].break_dots.len()
                    + battle.units[enemy].shocks.len();
                if debuffs >= usize::from(cone.param_u8(3)) {
                    bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(cone.param_bp(4));
                }
            }
        }
        "cone.23022" if state.lc_stacks > 0 => {
            bonuses.attack_bp = bonuses
                .attack_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(1));
            if context.kind == DamageKind::DamageOverTime {
                bonuses.defense_ignore_bp = bonuses
                    .defense_ignore_bp
                    .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(2));
            }
        }
        "cone.23024" if state.lc_flag => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
            if context.ultimate {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.23059" => {
            if let Some(enemy) = context.enemy
                && battle.units[enemy]
                    .debuffs
                    .iter()
                    .any(|d| d.source == source && d.kind == DebuffKind::Unnerved)
            {
                bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(4));
            }
        }
        "cone.24003"
            if context.kind == DamageKind::DamageOverTime && turn < state.lc_buff_expires_turn =>
        {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        _ => {}
    }
}
