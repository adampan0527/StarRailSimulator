//! Relic set combat trigger dispatcher (34 cavern sets + 30 planar ornament sets).

mod cavern;
mod planar;

use crate::{
    Action, DamageKind,
    fixture::{Element, Target},
};

use super::super::{
    Battle,
    support::{OffenseBuffs, OffenseContext},
};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    cavern::on_battle_start(battle, actor);
    planar::on_battle_start(battle, actor);
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    cavern::on_turn_start(battle, actor);
}

pub(super) fn before_action(
    battle: &mut Battle<'_>,
    actor: usize,
    action: Action,
    primary_target: Option<usize>,
    target_mode: Target,
) {
    cavern::before_action(battle, actor, action, primary_target, target_mode);
}

pub(super) fn after_action(
    battle: &mut Battle<'_>,
    actor: usize,
    action: Action,
    primary_target: Option<usize>,
    target_mode: Target,
) {
    cavern::after_action(battle, actor, action, primary_target, target_mode);
    planar::after_action(battle, actor, action);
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
    cavern::on_hit_dealt(battle, owner, actor, target, element, kind, origin);
    planar::on_hit_dealt(battle, owner, target);
}

pub(super) fn on_follow_up(battle: &mut Battle<'_>, owner: usize) {
    cavern::on_follow_up(battle, owner);
    planar::on_follow_up(battle, owner);
}

pub(super) fn on_weakness_break(battle: &mut Battle<'_>, owner: usize, _target: usize) {
    cavern::on_weakness_break(battle, owner);
}

pub(super) fn on_enemy_defeated(battle: &mut Battle<'_>, _killer: usize, _target: usize) {
    planar::on_enemy_defeated(battle);
}

pub(super) fn on_ally_hit_or_hp_loss(battle: &mut Battle<'_>, target: usize) {
    cavern::on_ally_hit_or_hp_loss(battle, target);
}

pub(super) fn on_heal(battle: &mut Battle<'_>, owner: usize, actor: usize, target: usize) {
    cavern::on_heal(battle, owner, actor, target);
}

pub(super) fn add_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    cavern::add_offense_buffs(battle, bonuses, source, context);
    planar::add_offense_buffs(battle, bonuses, source, context);
}

pub(super) fn speed_bonus_bp(battle: &Battle<'_>, actor: usize) -> u32 {
    cavern::speed_bonus_bp(battle, actor).saturating_add(planar::speed_bonus_bp(battle, actor))
}

pub(super) fn unit_speed_points(battle: &Battle<'_>, actor: usize) -> u64 {
    let stats = &battle.plan.units[actor].stats;
    (stats.base_speed_micros + stats.flat_speed_micros) / 1_000_000
}

pub(super) fn has_active_memosprite(battle: &Battle<'_>, owner: usize) -> bool {
    battle
        .memosprite(owner)
        .is_some_and(|sprite| battle.units[sprite].hp > 0 && !battle.units[sprite].departed)
}

pub(super) fn belongs_to_owner(battle: &Battle<'_>, owner: usize, unit: usize) -> bool {
    unit == owner || battle.memosprite_owner(unit) == Some(owner)
}
