//! Combat trigger effects for all 23 Destruction light cones.

use crate::{Action, DamageKind};

use super::super::super::{
    Battle,
    combat_status::DebuffKind,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext, percentage_of},
};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23062" {
        let dur = cone.param_u32(3);
        battle.units[actor].equipment_state.lc_buff_expires_turn = dur;
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.as_ref() else {
        return;
    };
    if cone.cone_id == "cone.23044" {
        battle.units[actor].equipment_state.lc_flag = false;
    }
}

pub(super) fn before_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21042" if action.is_ultimate() => {
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::CritRate,
                cone.param_bp(1),
                cone.param_u32(2),
                Some("cone.21042"),
            );
        }
        "cone.23015" if action == Action::Basic => {
            let max_s = cone.param_u8(2);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
            let dur = cone.param_u32(1);
            let atk = u32::from(*s) * cone.param_bp(3);
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::AttackPercent,
                atk,
                dur,
                Some("cone.23015"),
            );
        }
        "cone.23039"
            if matches!(action, Action::Skill | Action::EnhancedSkill) || action.is_ultimate() =>
        {
            let max_hp = battle.effective_max_hp(actor);
            let cost = percentage_of(max_hp, cone.param_bp(1));
            let hp = battle.units[actor].hp;
            let actual_loss = cost.min(hp.saturating_sub(1));
            battle.units[actor].hp = hp - actual_loss;
            battle.units[actor].equipment_state.lc_stacks = if actual_loss > cone.param_u32(3) {
                2
            } else {
                1
            };
        }
        "cone.23045" if action.is_ultimate() => {
            let dur = cone.param_u32(3);
            let mut atk = cone.param_bp(5);
            let max_e = battle.plan.units[actor].kit.max_energy_milli();
            if max_e >= cone.param_u32(2) * 1_000 {
                let restore = percentage_of(max_e, cone.param_bp(4));
                battle.gain_energy(actor, actor, restore);
                atk = atk.saturating_add(cone.param_bp(1));
            }
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::AttackPercent,
                atk,
                dur,
                Some("cone.23045"),
            );
        }
        "cone.23062" if action.is_ultimate() => {
            let dur = cone.param_u32(3);
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn = turn.saturating_add(dur);
        }
        _ => {}
    }
}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21005" => {
            let bit = match action {
                Action::Basic => 1,
                Action::Skill | Action::EnhancedSkill => 2,
                Action::Ultimate | Action::EnhancedUltimate => 4,
                _ => 0,
            };
            battle.units[actor].equipment_state.lc_secondary_stacks |= bit;
            battle.units[actor].equipment_state.lc_stacks = battle.units[actor]
                .equipment_state
                .lc_secondary_stacks
                .count_ones() as u8;
        }
        "cone.23009" => {
            battle.units[actor].equipment_state.lc_flag = false;
        }
        "cone.23014" => {
            battle.units[actor].equipment_state.lc_stacks = 0;
        }
        "cone.23030" if action.is_ultimate() => {
            let max_s = cone.param_u8(1);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
            let turn = battle.units[actor].normal_turns;
            battle.units[actor].equipment_state.lc_buff_expires_turn = turn.saturating_add(2);
        }
        "cone.23039" => {
            battle.units[actor].equipment_state.lc_stacks = 0;
        }
        "cone.23044" if action.is_ultimate() => {
            battle.units[actor].equipment_state.lc_flag = true;
        }
        "cone.24000" => {
            let max_s = cone.param_u8(1);
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        _ => {}
    }
}

pub(super) fn on_hit_dealt(battle: &mut Battle<'_>, owner: usize, target: usize, kind: DamageKind) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23025" && kind.is_break() {
        let dur = cone.param_u32(3);
        battle.apply_debuff(
            owner,
            target,
            DebuffKind::Vulnerability,
            cone.param_bp(1),
            dur,
        );
    }
}

pub(super) fn on_weakness_break(battle: &mut Battle<'_>, owner: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.24000" {
        battle.apply_ally_buff_with_id(
            owner,
            owner,
            AllyBuffKind::Damage,
            cone.param_bp(2),
            cone.param_u32(3),
            Some("cone.24000"),
        );
    }
}

pub(super) fn on_enemy_defeated(battle: &mut Battle<'_>, killer: usize) {
    let Some(cone) = battle.plan.units[killer].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21019" => {
            battle.apply_ally_buff_with_id(
                killer,
                killer,
                AllyBuffKind::CritRate,
                cone.param_bp(1),
                cone.param_u32(2),
                Some("cone.21019"),
            );
        }
        "cone.21033" => {
            let heal = percentage_of(battle.plan.units[killer].stats.attack, cone.param_bp(1));
            battle.heal_unit(killer, killer, heal);
        }
        "cone.23002" => {
            let turn = battle.units[killer].normal_turns;
            if battle.units[killer].equipment_state.lc_cooldown_turn != turn + 1 {
                battle.units[killer].equipment_state.lc_cooldown_turn = turn + 1;
                let heal = percentage_of(battle.plan.units[killer].stats.attack, cone.param_bp(1));
                battle.heal_unit(killer, killer, heal);
                battle.apply_ally_buff_with_id(
                    killer,
                    killer,
                    AllyBuffKind::Damage,
                    cone.param_bp(2),
                    1,
                    Some("cone.23002"),
                );
            }
        }
        _ => {}
    }
}

pub(super) fn on_ally_hit(battle: &mut Battle<'_>, target: usize) {
    let Some(cone) = battle.plan.units[target].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21038" => {
            let turn = battle.units[target].normal_turns;
            let cd = cone.param_u32(4);
            if turn >= battle.units[target].equipment_state.lc_cooldown_turn {
                battle.units[target].equipment_state.lc_cooldown_turn = turn.saturating_add(cd);
                let heal = percentage_of(battle.effective_max_hp(target), cone.param_bp(2));
                battle.heal_unit(target, target, heal);
                battle.apply_ally_buff_with_id(
                    target,
                    target,
                    AllyBuffKind::Damage,
                    cone.param_bp(1),
                    cone.param_u32(3),
                    Some("cone.21038"),
                );
            }
        }
        "cone.22003" => {
            let turn = battle.units[target].normal_turns;
            if battle.units[target].equipment_state.lc_cooldown_turn != turn + 1 {
                battle.units[target].equipment_state.lc_cooldown_turn = turn + 1;
                battle.apply_ally_buff_with_id(
                    target,
                    target,
                    AllyBuffKind::CritDamage,
                    cone.param_bp(1),
                    cone.param_u32(2),
                    Some("cone.22003"),
                );
            }
        }
        "cone.23002" => {
            let turn = battle.units[target].normal_turns;
            if battle.units[target].equipment_state.lc_cooldown_turn != turn + 1 {
                battle.units[target].equipment_state.lc_cooldown_turn = turn + 1;
                let heal = percentage_of(battle.plan.units[target].stats.attack, cone.param_bp(1));
                battle.heal_unit(target, target, heal);
                battle.apply_ally_buff_with_id(
                    target,
                    target,
                    AllyBuffKind::Damage,
                    cone.param_bp(2),
                    1,
                    Some("cone.23002"),
                );
            }
        }
        "cone.23009" => {
            battle.units[target].equipment_state.lc_flag = true;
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

    if cone.cone_id == "cone.23062" && turn < state.lc_buff_expires_turn {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(cone.param_bp(4));
    }
    if context.actor != source {
        return;
    }
    let is_basic = context.kind == DamageKind::Direct && battle.action == Some(Action::Basic);

    match cone.cone_id.as_str() {
        "cone.20002" if is_basic || context.direct_skill => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(0));
        }
        "cone.20009" => {
            if let Some(enemy) = context.enemy {
                let (hp, max_hp) = battle.hp(enemy);
                if u64::from(hp) * 10_000 > u64::from(max_hp.max(1)) * u64::from(cone.param_bp(0)) {
                    bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
                }
            }
        }
        "cone.20016" => {
            let max_hp = battle.effective_max_hp(source).max(1);
            if u64::from(battle.units[source].hp) * 10_000
                < u64::from(max_hp) * u64::from(cone.param_bp(0))
            {
                bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(cone.param_bp(1));
            }
        }
        "cone.21005" if state.lc_stacks > 0 => {
            bonuses.attack_bp = bonuses
                .attack_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(0));
        }
        "cone.21012" => {
            if let Some(enemy) = context.enemy {
                let (ehp, emax) = battle.hp(enemy);
                let ahp = battle.units[source].hp;
                let amax = battle.effective_max_hp(source).max(1);
                if u64::from(ehp) * u64::from(amax) >= u64::from(ahp) * u64::from(emax.max(1)) {
                    bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
                }
            }
        }
        "cone.21026" => {
            if let Some(enemy) = context.enemy
                && (!battle.units[enemy].skill_dots.is_empty()
                    || !battle.units[enemy].break_dots.is_empty())
            {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
            }
        }
        "cone.21058" if context.direct_skill || context.ultimate => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.23009" if state.lc_flag => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
        }
        "cone.23014" if state.lc_stacks > 0 => {
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(2));
            if state.lc_stacks >= cone.param_u8(1) {
                bonuses.defense_ignore_bp =
                    bonuses.defense_ignore_bp.saturating_add(cone.param_bp(3));
            }
        }
        "cone.23030"
            if context.follow_up && turn < state.lc_buff_expires_turn && state.lc_stacks > 0 =>
        {
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(2));
        }
        "cone.23039" if state.lc_stacks > 0 => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
            if state.lc_stacks >= 2 {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(4));
            }
        }
        "cone.23044" => {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(1));
            if state.lc_flag {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.23062" if context.ultimate => {
            let max_e = battle.plan.units[source].kit.max_energy_milli() / 1_000;
            let dmg = (f64::from(max_e) * cone.param(2) * 10_000.0)
                .round()
                .min(f64::from(cone.param_bp(5))) as u32;
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(dmg);
        }
        "cone.24000" if state.lc_stacks > 0 => {
            bonuses.attack_bp = bonuses
                .attack_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(0));
        }
        _ => {}
    }
}
