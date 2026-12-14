//! Combat trigger effects for all 21 Hunt light cones.

use crate::{Action, DamageKind};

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
        "cone.20000" => {
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::CritRate,
                cone.param_bp(0),
                cone.param_u32(1),
                Some("cone.20000"),
            );
        }
        "cone.21024" => {
            battle.units[actor].equipment_state.lc_flag = true;
        }
        "cone.21047" => {
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::SpeedPercent,
                cone.param_bp(1),
                cone.param_u32(2),
                Some("cone.21047"),
            );
        }
        "cone.23046" => {
            let sp_cap = battle.skill_point_cap();
            if sp_cap >= cone.param_u8(1) {
                battle.units[actor].equipment_state.lc_flag = true;
            }
        }
        "cone.23056" => {
            let dur = cone.param_u32(2);
            battle.units[actor].equipment_state.lc_buff_expires_turn = dur;
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::AttackPercent,
                cone.param_bp(3),
                dur,
                Some("cone.23056"),
            );
            let vuln = cone.param_bp(4);
            for enemy in battle.enemies() {
                battle.apply_debuff(actor, enemy, DebuffKind::Vulnerability, vuln, dur);
            }
        }
        _ => {}
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.as_ref() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21024" => {
            battle.units[actor].equipment_state.lc_flag = true;
        }
        "cone.21037" => {
            battle.units[actor].equipment_state.lc_stacks = 0;
        }
        "cone.23031" => {
            let s = &mut battle.units[actor].equipment_state.lc_stacks;
            *s = s.saturating_sub(1);
        }
        _ => {}
    }
}

pub(super) fn before_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23020" && action.is_ultimate() {
        let dur = cone.param_u32(5);
        let turn = battle.units[actor].normal_turns;
        battle.units[actor].equipment_state.lc_buff_expires_turn = turn.saturating_add(dur);
    }
}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23046" && matches!(action, Action::Skill | Action::EnhancedSkill) {
        let max_s = cone.param_u8(4);
        let s = &mut battle.units[actor].equipment_state.lc_stacks;
        *s = (*s + 1).min(max_s);
    }
}

pub(super) fn on_hit_dealt(battle: &mut Battle<'_>, owner: usize, target: usize, kind: DamageKind) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.21010" => {
            let max_s = cone.param_u8(1);
            let prev = battle.units[owner].equipment_state.lc_secondary_stacks as usize;
            if prev == target + 1 {
                let s = &mut battle.units[owner].equipment_state.lc_stacks;
                *s = (*s + 1).min(max_s);
            } else {
                battle.units[owner].equipment_state.lc_secondary_stacks = (target + 1) as u8;
                battle.units[owner].equipment_state.lc_stacks = 1;
            }
        }
        "cone.21037" => {
            let max_s = cone.param_u8(2);
            let s = &mut battle.units[owner].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        "cone.21047" if kind.is_break() => {
            let turn = battle.units[owner].normal_turns;
            if battle.units[owner].equipment_state.lc_cooldown_turn != turn + 1 {
                battle.units[owner].equipment_state.lc_cooldown_turn = turn + 1;
                battle.apply_ally_buff_with_id(
                    owner,
                    owner,
                    AllyBuffKind::SpeedPercent,
                    cone.param_bp(1),
                    cone.param_u32(2),
                    Some("cone.21047"),
                );
            }
        }
        "cone.23016" if kind == DamageKind::FollowUp => {
            let cd = cone.param_bp(2);
            battle.apply_debuff(owner, target, DebuffKind::Unnerved, cd, 99);
        }
        _ => {}
    }
}

pub(super) fn on_follow_up(battle: &mut Battle<'_>, owner: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.22008" => {
            let max_s = cone.param_u8(3);
            let s = &mut battle.units[owner].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
            let val = u32::from(*s) * cone.param_bp(1);
            battle.apply_ally_buff_with_id(
                owner,
                owner,
                AllyBuffKind::CritDamage,
                val,
                cone.param_u32(2),
                Some("cone.22008"),
            );
        }
        "cone.23031" => {
            let max_s = cone.param_u8(2);
            let s = &mut battle.units[owner].equipment_state.lc_stacks;
            *s = (*s + 1).min(max_s);
        }
        "cone.23056" => {
            let req = cone.param_u8(1).max(1);
            battle.units[owner].equipment_state.lc_secondary_stacks += 1;
            if battle.units[owner].equipment_state.lc_secondary_stacks >= req {
                battle.units[owner].equipment_state.lc_secondary_stacks = 0;
                let dur = cone.param_u32(2);
                let turn = battle.units[owner].normal_turns;
                battle.units[owner].equipment_state.lc_buff_expires_turn = turn.saturating_add(dur);
                battle.apply_ally_buff_with_id(
                    owner,
                    owner,
                    AllyBuffKind::AttackPercent,
                    cone.param_bp(3),
                    dur,
                    Some("cone.23056"),
                );
                let vuln = cone.param_bp(4);
                for enemy in battle.enemies() {
                    battle.apply_debuff(owner, enemy, DebuffKind::Vulnerability, vuln, dur);
                }
            }
        }
        _ => {}
    }
}

pub(super) fn on_weakness_break(_battle: &mut Battle<'_>, _owner: usize) {}

pub(super) fn on_enemy_defeated(battle: &mut Battle<'_>, killer: usize) {
    let Some(cone) = battle.plan.units[killer].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.20007" => {
            battle.apply_ally_buff_with_id(
                killer,
                killer,
                AllyBuffKind::AttackPercent,
                cone.param_bp(0),
                cone.param_u32(1),
                Some("cone.20007"),
            );
        }
        "cone.20014" => {
            battle.apply_ally_buff_with_id(
                killer,
                killer,
                AllyBuffKind::SpeedPercent,
                cone.param_bp(0),
                cone.param_u32(1),
                Some("cone.20014"),
            );
        }
        "cone.24001" => {
            battle.apply_ally_buff_with_id(
                killer,
                killer,
                AllyBuffKind::AttackPercent,
                cone.param_bp(3),
                cone.param_u32(4),
                Some("cone.24001"),
            );
        }
        _ => {}
    }
}

pub(super) fn on_ally_hit(battle: &mut Battle<'_>, target: usize) {
    if let Some(cone) = battle.plan.units[target].equipment.light_cone.as_ref()
        && cone.cone_id == "cone.21024"
    {
        battle.units[target].equipment_state.lc_flag = false;
    }
}

pub(super) fn speed_bonus_bp(battle: &Battle<'_>, actor: usize) -> u32 {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.as_ref() else {
        return 0;
    };
    match cone.cone_id.as_str() {
        "cone.21024" if battle.units[actor].equipment_state.lc_flag => cone.param_bp(0),
        "cone.23027" if battle.plan.units[actor].stats.break_effect_bp >= cone.param_bp(1) => {
            cone.param_bp(3)
        }
        _ => 0,
    }
}

pub(super) fn add_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    if context.actor != source {
        return;
    }
    let Some(cone) = battle.plan.units[source].equipment.light_cone.as_ref() else {
        return;
    };
    let state = &battle.units[source].equipment_state;
    let turn = battle.units[source].normal_turns;
    let is_basic = context.kind == DamageKind::Direct && battle.action == Some(Action::Basic);

    match cone.cone_id.as_str() {
        "cone.21003" => {
            let living = battle.enemies().filter(|&e| battle.units[e].hp > 0).count();
            if living <= 2 {
                bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(cone.param_bp(1));
            }
        }
        "cone.21010" if state.lc_stacks > 0 => {
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(0));
        }
        "cone.21017" if is_basic || context.direct_skill => {
            let mut dmg = cone.param_bp(0);
            let max_e = battle.plan.units[source].kit.max_energy_milli();
            if max_e > 0 && battle.units[source].energy_milli >= max_e {
                dmg = dmg.saturating_add(cone.param_bp(1));
            }
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(dmg);
        }
        "cone.21024" if state.lc_flag => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.21037" if state.lc_stacks > 0 => {
            bonuses.crit_damage_bp = bonuses
                .crit_damage_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(1));
        }
        "cone.21062" if context.direct_skill || context.follow_up => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.23001" => {
            let stats = &battle.plan.units[source].stats;
            let spd = (stats.base_speed_micros + stats.flat_speed_micros) / 1_000_000;
            let step = u64::from(cone.param_u32(1).max(1));
            let stacks = spd.saturating_sub(100) / step;
            let stacks = stacks.min(u64::from(cone.param_u32(4))) as u32;
            if is_basic || context.direct_skill {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(stacks * cone.param_bp(2));
            }
            if context.ultimate {
                bonuses.crit_damage_bp = bonuses
                    .crit_damage_bp
                    .saturating_add(stacks * cone.param_bp(3));
            }
        }
        "cone.23016" if context.follow_up => {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
        }
        "cone.23020" => {
            if let Some(enemy) = context.enemy {
                let debuffs = (battle.units[enemy].debuffs.len()
                    + battle.units[enemy].skill_dots.len()
                    + battle.units[enemy].break_dots.len()
                    + battle.units[enemy].shocks.len())
                .min(usize::from(cone.param_u8(2))) as u32;
                bonuses.crit_damage_bp = bonuses
                    .crit_damage_bp
                    .saturating_add(debuffs * cone.param_bp(1));
            }
            if turn < state.lc_buff_expires_turn {
                bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(3));
                if context.follow_up {
                    bonuses.defense_ignore_bp =
                        bonuses.defense_ignore_bp.saturating_add(cone.param_bp(4));
                }
            }
        }
        "cone.23027" if context.break_damage => {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(cone.param_bp(2));
        }
        "cone.23031" if context.ultimate && state.lc_stacks > 0 => {
            bonuses.defense_ignore_bp = bonuses
                .defense_ignore_bp
                .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(1));
        }
        "cone.23046" => {
            if state.lc_flag {
                bonuses.attack_bp = bonuses.attack_bp.saturating_add(cone.param_bp(2));
            }
            if state.lc_stacks > 0 {
                bonuses.attack_bp = bonuses
                    .attack_bp
                    .saturating_add(u32::from(state.lc_stacks) * cone.param_bp(3));
            }
        }
        "cone.24001" => {
            if let Some(enemy) = context.enemy {
                let (hp, max_hp) = battle.hp(enemy);
                let threshold = u64::from(cone.param_bp(1));
                if u64::from(hp) * 10_000 <= u64::from(max_hp.max(1)) * threshold {
                    bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(cone.param_bp(2));
                }
            }
        }
        _ => {}
    }
}
