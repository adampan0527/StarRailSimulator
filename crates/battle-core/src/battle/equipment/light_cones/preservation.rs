//! Combat trigger effects for all 16 Preservation light cones.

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
    if cone.cone_id == "cone.21023" {
        let dr = cone.param_bp(1);
        let dur = cone.param_u32(2);
        for ally in battle.allies() {
            battle.apply_ally_buff_with_id(
                actor,
                ally,
                AllyBuffKind::DamageReduction,
                dr,
                dur,
                Some("cone.21023"),
            );
        }
    }
}

pub(super) fn before_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.20010" if action.is_ultimate() => {
            let heal = percentage_of(battle.effective_max_hp(actor), cone.param_bp(0));
            battle.heal_unit(actor, actor, heal);
        }
        "cone.23051" if action.is_ultimate() => {
            let atk = battle.plan.units[actor].stats.attack;
            let heal_all = percentage_of(atk, cone.param_bp(4));
            let dur = cone.param_u32(3);
            let dmg = cone.param_bp(1);
            let extra = cone.param_bp(2);
            for ally in battle.allies() {
                battle.heal_unit(actor, ally, heal_all);
                let has_summon = battle.units[ally].summon_turn.is_some()
                    || battle
                        .memosprite(ally)
                        .is_some_and(|s| battle.units[s].hp > 0);
                let bonus = if has_summon {
                    dmg.saturating_add(extra)
                } else {
                    dmg
                };
                battle.apply_ally_buff_with_id(
                    actor,
                    ally,
                    AllyBuffKind::Damage,
                    bonus,
                    dur,
                    Some("cone.23051"),
                );
            }
        }
        _ => {}
    }
}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23023"
        && matches!(action, Action::Skill | Action::EnhancedSkill)
        && battle.allies().any(|a| !battle.units[a].shields.is_empty())
    {
        battle.apply_ally_buff_with_id(
            actor,
            actor,
            AllyBuffKind::CritDamage,
            cone.param_bp(1),
            cone.param_u32(2),
            Some("cone.23023"),
        );
    }
}

pub(super) fn on_hit_dealt(battle: &mut Battle<'_>, owner: usize, target: usize, kind: DamageKind) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23023"
        && kind == DamageKind::FollowUp
        && battle.roll_effect(owner, target, cone.param_bp(3))
    {
        battle.apply_debuff(
            owner,
            target,
            DebuffKind::Vulnerability,
            cone.param_bp(4),
            cone.param_u32(5),
        );
    }
}

pub(super) fn on_weakness_break(battle: &mut Battle<'_>, owner: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.20017" {
        let heal = percentage_of(battle.effective_max_hp(owner), cone.param_bp(0));
        battle.heal_unit(owner, owner, heal);
    }
}

pub(super) fn on_ally_hit(battle: &mut Battle<'_>, target: usize) {
    let Some(cone) = battle.plan.units[target].equipment.light_cone.clone() else {
        return;
    };
    match cone.cone_id.as_str() {
        "cone.23005" => {
            battle.apply_ally_buff_with_id(
                target,
                target,
                AllyBuffKind::DefensePercent,
                cone.param_bp(2),
                1,
                Some("cone.23005"),
            );
        }
        "cone.23011" => {
            let dmg = cone.param_bp(1);
            let dur = cone.param_u32(4);
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    target,
                    ally,
                    AllyBuffKind::Damage,
                    dmg,
                    dur,
                    Some("cone.23011"),
                );
            }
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

    if cone.cone_id == "cone.21053" && !battle.units[context.actor].shields.is_empty() {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(1));
    }
    if context.actor != source {
        return;
    }

    match cone.cone_id.as_str() {
        "cone.20003" => {
            let max_hp = battle.effective_max_hp(source).max(1);
            if u64::from(battle.units[source].hp) * 10_000
                < u64::from(max_hp) * u64::from(cone.param_bp(1))
            {
                bonuses.defense_bp = bonuses.defense_bp.saturating_add(cone.param_bp(2));
            }
        }
        "cone.21039" => {
            let def = battle.plan.units[source].stats.defense;
            let step = cone.param_u32(1).max(1);
            let stacks = def / step;
            let dmg = (f64::from(stacks) * cone.param(2) * 10_000.0)
                .round()
                .min(f64::from(cone.param_bp(3))) as u32;
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(dmg);
        }
        "cone.21043" => {
            let shielded = battle
                .allies()
                .filter(|&a| battle.units[a].hp > 0 && !battle.units[a].shields.is_empty())
                .count() as u32;
            bonuses.damage_bp = bonuses
                .damage_bp
                .saturating_add(shielded * cone.param_bp(1));
        }
        _ => {}
    }
}
