//! Light cone combat trigger dispatcher (all 172 light cones across 9 paths).

mod abundance;
mod destruction;
mod elation;
mod erudition;
mod harmony;
mod hunt;
mod nihility;
mod preservation;
mod remembrance;

use crate::{
    Action, DamageKind,
    fixture::{Element, Target},
};

use super::super::{
    Battle, CombatPath,
    support::{OffenseBuffs, OffenseContext},
};

fn unit_path(battle: &Battle<'_>, actor: usize) -> Option<CombatPath> {
    battle.plan.units[actor].equipment.light_cone.as_ref()?;
    battle.plan.units[actor].combat_type.map(|t| t.path)
}

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    match unit_path(battle, actor) {
        Some(CombatPath::Hunt) => hunt::on_battle_start(battle, actor),
        Some(CombatPath::Destruction) => destruction::on_battle_start(battle, actor),
        Some(CombatPath::Erudition) => erudition::on_battle_start(battle, actor),
        Some(CombatPath::Nihility) => nihility::on_battle_start(battle, actor),
        Some(CombatPath::Harmony) => harmony::on_battle_start(battle, actor),
        Some(CombatPath::Preservation) => preservation::on_battle_start(battle, actor),
        Some(CombatPath::Abundance) => abundance::on_battle_start(battle, actor),
        Some(CombatPath::Remembrance) => remembrance::on_battle_start(battle, actor),
        Some(CombatPath::Elation) => elation::on_battle_start(battle, actor),
        None => {}
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    match unit_path(battle, actor) {
        Some(CombatPath::Hunt) => hunt::on_turn_start(battle, actor),
        Some(CombatPath::Destruction) => destruction::on_turn_start(battle, actor),
        Some(CombatPath::Erudition) => erudition::on_turn_start(battle, actor),
        Some(CombatPath::Nihility) => nihility::on_turn_start(battle, actor),
        Some(CombatPath::Harmony) => harmony::on_turn_start(battle, actor),
        Some(CombatPath::Abundance) => abundance::on_turn_start(battle, actor),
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
    match unit_path(battle, actor) {
        Some(CombatPath::Hunt) => hunt::before_action(battle, actor, action),
        Some(CombatPath::Destruction) => destruction::before_action(battle, actor, action),
        Some(CombatPath::Erudition) => erudition::before_action(battle, actor, action),
        Some(CombatPath::Nihility) => nihility::before_action(battle, actor, action),
        Some(CombatPath::Harmony) => {
            harmony::before_action(battle, actor, action, primary_target, target_mode);
        }
        Some(CombatPath::Preservation) => preservation::before_action(battle, actor, action),
        Some(CombatPath::Abundance) => abundance::before_action(battle, actor, action),
        Some(CombatPath::Remembrance) => remembrance::before_action(battle, actor, action),
        Some(CombatPath::Elation) => {
            elation::before_action(battle, actor, action, primary_target, target_mode);
        }
        None => {}
    }
}

pub(super) fn after_action(
    battle: &mut Battle<'_>,
    actor: usize,
    action: Action,
    primary_target: Option<usize>,
    target_mode: Target,
) {
    match unit_path(battle, actor) {
        Some(CombatPath::Hunt) => hunt::after_action(battle, actor, action),
        Some(CombatPath::Destruction) => destruction::after_action(battle, actor, action),
        Some(CombatPath::Erudition) => erudition::after_action(battle, actor, action),
        Some(CombatPath::Nihility) => nihility::after_action(battle, actor, action),
        Some(CombatPath::Harmony) => {
            harmony::after_action(battle, actor, action, primary_target, target_mode);
        }
        Some(CombatPath::Preservation) => preservation::after_action(battle, actor, action),
        Some(CombatPath::Abundance) => abundance::after_action(battle, actor, action),
        Some(CombatPath::Remembrance) => remembrance::after_action(battle, actor, action),
        Some(CombatPath::Elation) => {
            elation::after_action(battle, actor, action, primary_target, target_mode);
        }
        None => {}
    }
    // Cross-ally observers for after_action
    for ally in battle.allies() {
        if battle.units[ally].hp == 0 {
            continue;
        }
        if let Some(cone) = battle.plan.units[ally].equipment.light_cone.as_ref() {
            match cone.cone_id.as_str() {
                "cone.23061" if battle.attack_sp_spent >= cone.param_u8(2) => {
                    let dur = cone.param_u32(3);
                    let turn = battle.units[ally].normal_turns;
                    battle.units[ally].equipment_state.lc_buff_expires_turn =
                        turn.saturating_add(dur);
                }
                "cone.23017" if action.is_ultimate() => {
                    let ratio = cone.param_bp(1);
                    if let Some(lowest) = battle
                        .allies()
                        .filter(|&u| battle.units[u].hp > 0)
                        .min_by_key(|&u| {
                            u64::from(battle.units[u].hp) * 10_000
                                / u64::from(battle.effective_max_hp(u).max(1))
                        })
                    {
                        let heal = super::super::support::percentage_of(
                            battle.effective_max_hp(lowest),
                            ratio,
                        );
                        battle.heal_unit(ally, lowest, heal);
                    }
                }
                _ => {}
            }
        }
    }
}

pub(super) fn on_hit_dealt(
    battle: &mut Battle<'_>,
    owner: usize,
    actor: usize,
    target: usize,
    element: Element,
    kind: DamageKind,
    origin: Option<Action>,
) {
    match unit_path(battle, owner) {
        Some(CombatPath::Hunt) => hunt::on_hit_dealt(battle, owner, target, kind),
        Some(CombatPath::Destruction) => destruction::on_hit_dealt(battle, owner, target, kind),
        Some(CombatPath::Erudition) => erudition::on_hit_dealt(battle, owner, target, kind),
        Some(CombatPath::Nihility) => nihility::on_hit_dealt(battle, owner, target, element, kind),
        Some(CombatPath::Harmony) => harmony::on_hit_dealt(battle, owner, origin),
        Some(CombatPath::Preservation) => preservation::on_hit_dealt(battle, owner, target, kind),
        Some(CombatPath::Abundance) => abundance::on_hit_dealt(battle, owner, target),
        Some(CombatPath::Remembrance) => remembrance::on_hit_dealt(battle, owner, actor, target),
        Some(CombatPath::Elation) => {}
        None => {}
    }
}

pub(super) fn on_follow_up(battle: &mut Battle<'_>, owner: usize) {
    match unit_path(battle, owner) {
        Some(CombatPath::Hunt) => hunt::on_follow_up(battle, owner),
        Some(CombatPath::Erudition) => erudition::on_follow_up(battle, owner),
        Some(CombatPath::Harmony) => harmony::on_follow_up(battle, owner),
        _ => {}
    }
}

pub(super) fn on_weakness_break(battle: &mut Battle<'_>, owner: usize, target: usize) {
    match unit_path(battle, owner) {
        Some(CombatPath::Hunt) => hunt::on_weakness_break(battle, owner),
        Some(CombatPath::Destruction) => destruction::on_weakness_break(battle, owner),
        Some(CombatPath::Erudition) => erudition::on_weakness_break(battle, owner),
        Some(CombatPath::Nihility) => nihility::on_weakness_break(battle, owner, target),
        Some(CombatPath::Preservation) => preservation::on_weakness_break(battle, owner),
        _ => {}
    }
    // Any-ally observers on weakness break
    for ally in battle.allies() {
        if battle.units[ally].hp == 0 || ally == owner {
            continue;
        }
        if let Some(cone) = battle.plan.units[ally].equipment.light_cone.as_ref() {
            if cone.cone_id == "cone.23000" {
                let turn = battle.units[ally].normal_turns;
                battle.units[ally].equipment_state.lc_buff_expires_turn = turn.saturating_add(1);
            } else if cone.cone_id == "cone.23035" {
                let chance = cone.param_bp(1);
                let vuln = cone.param_bp(2);
                let dur = cone.param_u32(3);
                if battle.roll_effect(ally, target, chance) {
                    battle.apply_debuff(
                        ally,
                        target,
                        super::super::combat_status::DebuffKind::Vulnerability,
                        vuln,
                        dur,
                    );
                }
            }
        }
    }
}

pub(super) fn on_enemy_defeated(battle: &mut Battle<'_>, killer: usize, target: usize) {
    if killer < battle.plan.ally_count {
        match unit_path(battle, killer) {
            Some(CombatPath::Hunt) => hunt::on_enemy_defeated(battle, killer),
            Some(CombatPath::Destruction) => destruction::on_enemy_defeated(battle, killer),
            Some(CombatPath::Erudition) => erudition::on_enemy_defeated(battle, killer),
            Some(CombatPath::Nihility) => nihility::on_enemy_defeated(battle, killer, target),
            _ => {}
        }
    }
}

pub(super) fn on_ally_hit_or_hp_loss(battle: &mut Battle<'_>, target: usize) {
    match unit_path(battle, target) {
        Some(CombatPath::Hunt) => hunt::on_ally_hit(battle, target),
        Some(CombatPath::Destruction) => destruction::on_ally_hit(battle, target),
        Some(CombatPath::Harmony) => harmony::on_ally_hit(battle, target),
        Some(CombatPath::Preservation) => preservation::on_ally_hit(battle, target),
        Some(CombatPath::Remembrance) => remembrance::on_ally_hit(battle, target),
        _ => {}
    }
    // Cross-ally observer: cone.23014 (I Shall Be My Own Sword)
    for ally in battle.allies() {
        if ally != target
            && battle.units[ally].hp > 0
            && let Some(cone) = battle.plan.units[ally].equipment.light_cone.as_ref()
            && cone.cone_id == "cone.23014"
        {
            let max_s = cone.param_u8(1);
            let stacks = &mut battle.units[ally].equipment_state.lc_stacks;
            *stacks = (*stacks + 1).min(max_s);
        }
    }
}

pub(super) fn on_heal(battle: &mut Battle<'_>, owner: usize, _actor: usize, target: usize) {
    if let Some(CombatPath::Abundance) = unit_path(battle, owner) {
        abundance::on_heal(battle, owner, target);
    }
    if target < battle.plan.ally_count
        && let Some(cone) = battle.plan.units[target].equipment.light_cone.as_ref()
        && cone.cone_id == "cone.22003"
    {
        let turn = battle.units[target].normal_turns;
        if battle.units[target].equipment_state.lc_cooldown_turn != turn + 1 {
            battle.units[target].equipment_state.lc_cooldown_turn = turn + 1;
            let cd = cone.param_bp(1);
            let dur = cone.param_u32(2);
            battle.apply_ally_buff_with_id(
                target,
                target,
                super::super::support::AllyBuffKind::CritDamage,
                cd,
                dur,
                Some("cone.22003"),
            );
        }
    }
}

pub(super) fn add_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    match unit_path(battle, source) {
        Some(CombatPath::Hunt) => hunt::add_offense_buffs(battle, bonuses, source, context),
        Some(CombatPath::Destruction) => {
            destruction::add_offense_buffs(battle, bonuses, source, context);
        }
        Some(CombatPath::Erudition) => {
            erudition::add_offense_buffs(battle, bonuses, source, context);
        }
        Some(CombatPath::Nihility) => {
            nihility::add_offense_buffs(battle, bonuses, source, context);
        }
        Some(CombatPath::Harmony) => harmony::add_offense_buffs(battle, bonuses, source, context),
        Some(CombatPath::Preservation) => {
            preservation::add_offense_buffs(battle, bonuses, source, context);
        }
        Some(CombatPath::Abundance) => {
            abundance::add_offense_buffs(battle, bonuses, source, context);
        }
        Some(CombatPath::Remembrance) => {
            remembrance::add_offense_buffs(battle, bonuses, source, context);
        }
        Some(CombatPath::Elation) => elation::add_offense_buffs(battle, bonuses, source, context),
        None => {}
    }
}

pub(super) fn speed_bonus_bp(battle: &Battle<'_>, actor: usize) -> u32 {
    let mut bonus = match unit_path(battle, actor) {
        Some(CombatPath::Hunt) => hunt::speed_bonus_bp(battle, actor),
        Some(CombatPath::Nihility) => nihility::speed_bonus_bp(battle, actor),
        Some(CombatPath::Elation) => elation::speed_bonus_bp(battle, actor),
        _ => 0,
    };
    for ally in battle.allies() {
        if battle.units[ally].hp > 0
            && let Some(cone) = battle.plan.units[ally].equipment.light_cone.as_ref()
            && cone.cone_id == "cone.23063"
            && battle.units[ally].normal_turns
                < battle.units[ally].equipment_state.lc_buff_expires_turn
        {
            bonus = bonus.saturating_add(cone.param_bp(2));
        }
    }
    bonus
}
