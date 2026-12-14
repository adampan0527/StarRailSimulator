//! Combat trigger effects for all 16 Abundance light cones.

use crate::Action;

use super::super::super::{
    Battle,
    combat_status::DebuffKind,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext, percentage_of},
};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.20008" {
        let energy = cone.param_u32(0) * 1_000;
        for ally in battle.allies() {
            battle.gain_energy(actor, ally, energy);
        }
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.21021" {
        let threshold = u64::from(cone.param_bp(0));
        let candidates: Vec<_> = battle
            .allies()
            .filter(|&a| {
                if a == actor || battle.units[a].hp == 0 {
                    return false;
                }
                let max_e = battle.plan.units[a].kit.max_energy_milli();
                max_e > 0
                    && u64::from(battle.units[a].energy_milli) * 10_000
                        < u64::from(max_e) * threshold
            })
            .collect();
        if !candidates.is_empty() {
            let pick = candidates[battle.rng.below(candidates.len() as u64) as usize];
            battle.gain_energy(actor, pick, cone.param_u32(1) * 1_000);
        }
    }
}

pub(super) fn before_action(_battle: &mut Battle<'_>, _actor: usize, _action: Action) {}

pub(super) fn after_action(battle: &mut Battle<'_>, actor: usize, action: Action) {
    let Some(cone) = battle.plan.units[actor].equipment.light_cone.clone() else {
        return;
    };
    let is_basic = action == Action::Basic;
    let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
    let is_ult = action.is_ultimate();

    match cone.cone_id.as_str() {
        "cone.20015" if is_basic => {
            battle.advance(actor, cone.param_bp(0) as u16);
        }
        "cone.21007" if is_skill => {
            let energy = (cone.param(1) * 1_000.0).round() as u32;
            for ally in battle.allies() {
                battle.gain_energy(actor, ally, energy);
            }
        }
        "cone.21028" if is_basic || is_skill => {
            let ratio = cone.param_bp(1);
            for ally in battle.allies() {
                let heal = percentage_of(battle.effective_max_hp(ally), ratio);
                battle.heal_unit(actor, ally, heal);
            }
        }
        "cone.21035" if is_basic => {
            let heal = percentage_of(battle.effective_max_hp(actor), cone.param_bp(1))
                .saturating_add(cone.param_u32(2));
            battle.heal_unit(actor, actor, heal);
        }
        "cone.23008" => {
            let targets = battle
                .attack_targets
                .len()
                .min(usize::from(cone.param_u8(3))) as u32;
            if targets > 0 {
                battle.gain_energy(
                    actor,
                    actor,
                    targets * (cone.param(2) * 1_000.0).round() as u32,
                );
            }
            if is_ult {
                let flat = cone.param_u32(1) * 1_000_000;
                for ally in battle.allies() {
                    battle.apply_ally_buff_with_id(
                        actor,
                        ally,
                        AllyBuffKind::SpeedFlat,
                        flat,
                        1,
                        Some("cone.23008"),
                    );
                }
            }
        }
        "cone.23032" if is_ult => {
            let mut vuln = cone.param_bp(1);
            if battle.plan.units[actor].stats.break_effect_bp >= cone.param_bp(2) {
                vuln = vuln.saturating_add(cone.param_bp(3));
            }
            let dur = cone.param_u32(4);
            let targets = battle.attack_targets.clone();
            for target in targets {
                battle.apply_debuff(actor, target, DebuffKind::Vulnerability, vuln, dur);
            }
        }
        _ => {}
    }
}

pub(super) fn on_hit_dealt(battle: &mut Battle<'_>, owner: usize, target: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.21048" && battle.units[target].toughness == 0 {
        let turn = battle.units[owner].normal_turns;
        if battle.units[owner].equipment_state.lc_cooldown_turn != turn + 1 {
            battle.units[owner].equipment_state.lc_cooldown_turn = turn + 1;
            battle.units[owner].equipment_state.lc_stacks = 0;
        }
        let max_t = cone.param_u8(2);
        if battle.units[owner].equipment_state.lc_stacks < max_t {
            battle.units[owner].equipment_state.lc_stacks += 1;
            battle.gain_energy(owner, owner, (cone.param(1) * 1_000.0).round() as u32);
        }
    }
}

pub(super) fn on_heal(battle: &mut Battle<'_>, owner: usize, target: usize) {
    let Some(cone) = battle.plan.units[owner].equipment.light_cone.clone() else {
        return;
    };
    if cone.cone_id == "cone.23017" && target < battle.plan.ally_count {
        let max_s = cone.param_u8(3);
        let dur = cone.param_u32(4);
        let s = &mut battle.units[target].equipment_state.lc_secondary_stacks;
        *s = (*s + 1).min(max_s);
        let atk = u32::from(*s) * cone.param_bp(2);
        battle.apply_ally_buff_with_id(
            owner,
            target,
            AllyBuffKind::AttackPercent,
            atk,
            dur,
            Some("cone.23017"),
        );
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
    if cone.cone_id == "cone.21055" {
        let max_hp = battle.effective_max_hp(context.actor).max(1);
        if u64::from(battle.units[context.actor].hp) * 10_000
            >= u64::from(max_hp) * u64::from(cone.param_bp(1))
        {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(cone.param_bp(2));
        }
    }
}
