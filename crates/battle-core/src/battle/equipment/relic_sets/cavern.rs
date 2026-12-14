//! Combat trigger effects for all 34 cavern relic sets (set.101–set.134).

use crate::{
    Action, DamageKind,
    fixture::{Element, Target},
};

use super::super::super::{
    Battle,
    combat_status::DebuffKind,
    support::{AllyBuffKind, OffenseBuffs, OffenseContext, percentage_of},
};
use super::{belongs_to_owner, has_active_memosprite, unit_speed_points};

pub(super) fn on_battle_start(battle: &mut Battle<'_>, actor: usize) {
    let eq = &battle.plan.units[actor].equipment;
    if eq.has_set("set.101", 4) {
        battle.restore_skill_points(actor, 1);
    }
    if eq.has_set("set.124", 4) {
        let speed = unit_speed_points(battle, actor);
        battle.units[actor].equipment_state.poet_crit_rate_bp = if speed < 95 {
            3_200
        } else if speed < 110 {
            2_000
        } else {
            0
        };
    }
    if eq.has_set("set.130", 4) {
        let speed = unit_speed_points(battle, actor);
        battle.units[actor].equipment_state.diviner_crit_rate_bp = if speed >= 160 {
            1_800
        } else if speed >= 120 {
            1_000
        } else {
            0
        };
    }
    if eq.has_set("set.131", 4) {
        battle.units[actor].equipment_state.navigator_stacks = 1;
    }
    if eq.has_set("set.132", 4) {
        battle.units[actor].equipment_state.smelter_ready = true;
    }
}

pub(super) fn on_turn_start(battle: &mut Battle<'_>, actor: usize) {
    let eq = &battle.plan.units[actor].equipment;
    if eq.has_set("set.106", 4) {
        let max_hp = battle.effective_max_hp(actor);
        if battle.units[actor].hp <= max_hp / 2 {
            let heal = percentage_of(max_hp, 800).max(1);
            battle.heal_unit(actor, actor, heal);
            battle.gain_energy(actor, actor, 5_000);
        }
    }
    if eq.has_set("set.131", 4) {
        let stacks = &mut battle.units[actor].equipment_state.navigator_stacks;
        *stacks = stacks.saturating_sub(1);
    }
}

pub(super) fn before_action(
    battle: &mut Battle<'_>,
    actor: usize,
    action: Action,
    primary_target: Option<usize>,
    target_mode: Target,
) {
    let is_ult = action.is_ultimate();
    let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
    let is_basic = action == Action::Basic;
    let targets_ally = matches!(
        target_mode,
        Target::Ally | Target::OtherAlly | Target::AllAllies | Target::SelfOnly
    );
    let single_ally = matches!(target_mode, Target::Ally | Target::OtherAlly)
        .then_some(primary_target)
        .flatten()
        .filter(|&t| t < battle.plan.ally_count);

    // Set 126 (Wavestrider Captain): gaining Help stack when targeted by another ally's ability
    grant_captain_help_stacks(battle, actor, single_ally, target_mode);

    let eq = &battle.plan.units[actor].equipment;
    if is_ult && eq.has_set("set.104", 4) {
        battle.apply_ally_buff_with_id(
            actor,
            actor,
            AllyBuffKind::CritDamage,
            2_500,
            2,
            Some("set.104"),
        );
    }
    if is_skill && eq.has_set("set.109", 4) {
        battle.apply_ally_buff_with_id(
            actor,
            actor,
            AllyBuffKind::AttackPercent,
            2_000,
            1,
            Some("set.109"),
        );
    }
    if is_ult && targets_ally && eq.has_set("set.114", 4) {
        for ally in battle.allies() {
            battle.apply_ally_buff_with_id(
                actor,
                ally,
                AllyBuffKind::SpeedPercent,
                1_200,
                1,
                Some("set.114"),
            );
        }
    }
    if is_ult && targets_ally && eq.has_set("set.118", 4) {
        for ally in battle.allies() {
            battle.apply_ally_buff_with_id(
                actor,
                ally,
                AllyBuffKind::BreakEffect,
                3_000,
                2,
                Some("set.118"),
            );
        }
    }
    apply_before_action_late_sets(battle, actor, is_basic, is_skill, is_ult, single_ally);
}

fn grant_captain_help_stacks(
    battle: &mut Battle<'_>,
    actor: usize,
    single_ally: Option<usize>,
    target_mode: Target,
) {
    if let Some(target) = single_ally
        && target != actor
        && battle.plan.units[target].equipment.has_set("set.126", 4)
    {
        let stacks = &mut battle.units[target].equipment_state.captain_help_stacks;
        *stacks = (*stacks + 1).min(2);
    } else if matches!(target_mode, Target::AllAllies) {
        for ally in battle.allies() {
            if ally != actor && battle.plan.units[ally].equipment.has_set("set.126", 4) {
                let stacks = &mut battle.units[ally].equipment_state.captain_help_stacks;
                *stacks = (*stacks + 1).min(2);
            }
        }
    }
}

fn apply_before_action_late_sets(
    battle: &mut Battle<'_>,
    actor: usize,
    is_basic: bool,
    is_skill: bool,
    is_ult: bool,
    single_ally: Option<usize>,
) {
    let eq = &battle.plan.units[actor].equipment;
    if (is_skill || is_ult)
        && let Some(target) = single_ally
        && eq.has_set("set.121", 4)
    {
        let turn = battle.units[target].normal_turns;
        let state = &mut battle.units[target].equipment_state;
        if turn > state.sacerdos_expires_turn {
            state.sacerdos_stacks = 0;
        }
        state.sacerdos_stacks = (state.sacerdos_stacks + 1).min(2);
        state.sacerdos_expires_turn = turn.saturating_add(2);
        let value = u32::from(state.sacerdos_stacks) * 1_800;
        battle.apply_ally_buff_with_id(
            actor,
            target,
            AllyBuffKind::CritDamage,
            value,
            2,
            Some("set.121"),
        );
    }
    if is_ult
        && eq.has_set("set.126", 4)
        && battle.units[actor].equipment_state.captain_help_stacks >= 2
    {
        battle.units[actor].equipment_state.captain_help_stacks = 0;
        battle.apply_ally_buff_with_id(
            actor,
            actor,
            AllyBuffKind::AttackPercent,
            4_800,
            1,
            Some("set.126"),
        );
    }
    if is_skill && eq.has_set("set.131", 4) {
        let stacks = &mut battle.units[actor].equipment_state.navigator_stacks;
        *stacks = (*stacks + 1).min(3);
    }
    if (is_skill || is_ult)
        && let Some(target) = single_ally
        && target != actor
        && eq.has_set("set.133", 4)
    {
        battle.apply_ally_buff_with_id(
            actor,
            target,
            AllyBuffKind::Elation,
            1_600,
            3,
            Some("set.133.e"),
        );
        if battle.standalone_punchline >= 10 {
            for ally in battle.allies() {
                battle.apply_ally_buff_with_id(
                    actor,
                    ally,
                    AllyBuffKind::CritDamage,
                    1_200,
                    3,
                    Some("set.133.cd"),
                );
            }
        }
    }
    if is_basic && eq.has_set("set.134", 4) {
        battle.apply_ally_buff_with_id(
            actor,
            actor,
            AllyBuffKind::AttackPercent,
            2_000,
            2,
            Some("set.134"),
        );
    }
}

pub(super) fn after_action(
    battle: &mut Battle<'_>,
    actor: usize,
    action: Action,
    _primary_target: Option<usize>,
    _target_mode: Target,
) {
    let is_ult = action.is_ultimate();
    let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
    let is_basic = action == Action::Basic;
    let eq = &battle.plan.units[actor].equipment;

    if is_skill && battle.units[actor].equipment_state.scholar_next_skill {
        battle.units[actor].equipment_state.scholar_next_skill = false;
    }
    if is_ult && eq.has_set("set.107", 4) {
        battle.units[actor].equipment_state.firesmith_next_fire = true;
    }
    if is_ult && eq.has_set("set.110", 4) {
        battle.advance(actor, 2_500);
    }
    if is_ult && eq.has_set("set.122", 4) {
        battle.units[actor].equipment_state.scholar_next_skill = true;
    }
    if (is_basic || is_skill) && eq.has_set("set.127", 4) {
        battle.units[actor].equipment_state.deliverer_active = has_active_memosprite(battle, actor);
    }
    if action == Action::ElationSkill
        && eq.has_set("set.130", 4)
        && !battle.units[actor]
            .equipment_state
            .diviner_elation_triggered
    {
        battle.units[actor]
            .equipment_state
            .diviner_elation_triggered = true;
        for ally in battle.allies() {
            battle.apply_ally_buff_with_id(
                actor,
                ally,
                AllyBuffKind::Elation,
                1_000,
                99,
                Some("set.130"),
            );
        }
    }
    if is_ult && eq.has_set("set.131", 4) {
        let stacks = &mut battle.units[actor].equipment_state.navigator_stacks;
        *stacks = stacks.saturating_sub(1);
    }
    if eq.has_set("set.132", 4) {
        battle.units[actor].equipment_state.smelter_ready = true;
    }
}

pub(super) fn on_hit_dealt(
    battle: &mut Battle<'_>,
    owner: usize,
    actor: usize,
    target: usize,
    element: Element,
    kind: DamageKind,
    _origin: Option<Action>,
) {
    let eq = &battle.plan.units[owner].equipment;
    if eq.has_set("set.105", 4) && actor == owner {
        let stacks = &mut battle.units[owner].equipment_state.champion_stacks;
        *stacks = (*stacks + 1).min(5);
    }
    if eq.has_set("set.107", 4)
        && actor == owner
        && element == Element::Fire
        && battle.units[owner].equipment_state.firesmith_next_fire
    {
        battle.units[owner].equipment_state.firesmith_next_fire = false;
    }
    if eq.has_set("set.115", 4) && kind == DamageKind::FollowUp {
        let turn = battle.units[owner].normal_turns;
        let state = &mut battle.units[owner].equipment_state;
        state.grand_duke_stacks = (state.grand_duke_stacks + 1).min(8);
        state.grand_duke_expires_turn = turn.saturating_add(3);
    }
    if eq.has_set("set.117", 4)
        && !battle.units[target].debuffs.is_empty()
        && battle.units[target]
            .debuffs
            .iter()
            .any(|d| d.source == owner)
    {
        let turn = battle.units[owner].normal_turns;
        battle.units[owner]
            .equipment_state
            .pioneer_doubled_expires_turn = turn.saturating_add(1);
    }
    if eq.has_set("set.123", 4) && battle.memosprite_owner(actor) == Some(owner) {
        battle.apply_ally_buff_with_id(
            owner,
            owner,
            AllyBuffKind::CritDamage,
            3_000,
            2,
            Some("set.123"),
        );
        battle.apply_ally_buff_with_id(
            owner,
            actor,
            AllyBuffKind::CritDamage,
            3_000,
            2,
            Some("set.123"),
        );
    }
    if eq.has_set("set.132", 4)
        && battle.units[owner].equipment_state.smelter_ready
        && battle.units[target].debuffs.iter().any(|d| {
            d.source == owner && matches!(d.kind, DebuffKind::DefenseDown | DebuffKind::DefenseBug)
        })
    {
        battle.units[owner].equipment_state.smelter_ready = false;
        let turn = battle.units[owner].normal_turns;
        battle.units[owner]
            .equipment_state
            .smelter_combust_expires_turn = turn.saturating_add(2);
    }
}

pub(super) fn on_follow_up(battle: &mut Battle<'_>, owner: usize) {
    let eq = &battle.plan.units[owner].equipment;
    if eq.has_set("set.115", 4) {
        battle.units[owner].equipment_state.grand_duke_stacks = 0;
    }
    if eq.has_set("set.120", 4) {
        let turn = battle.units[owner].normal_turns;
        battle.units[owner]
            .equipment_state
            .valorous_ult_expires_turn = turn.saturating_add(1);
    }
}

pub(super) fn on_weakness_break(battle: &mut Battle<'_>, owner: usize) {
    if battle.plan.units[owner].equipment.has_set("set.111", 4) {
        battle.gain_energy(owner, owner, 3_000);
    }
}

pub(super) fn on_ally_hit_or_hp_loss(battle: &mut Battle<'_>, target: usize) {
    let eq = &battle.plan.units[target].equipment;
    if eq.has_set("set.105", 4) {
        let stacks = &mut battle.units[target].equipment_state.champion_stacks;
        *stacks = (*stacks + 1).min(5);
    }
    if eq.has_set("set.113", 4) {
        let turn = battle.units[target].normal_turns;
        let state = &mut battle.units[target].equipment_state;
        if turn > state.longevous_expires_turn {
            state.longevous_stacks = 0;
        }
        state.longevous_stacks = (state.longevous_stacks + 1).min(2);
        state.longevous_expires_turn = turn.saturating_add(2);
    }
}

pub(super) fn on_heal(battle: &mut Battle<'_>, owner: usize, _actor: usize, target: usize) {
    if battle.plan.units[owner].equipment.has_set("set.125", 4)
        && !belongs_to_owner(battle, owner, target)
    {
        let turn = battle.units[owner].normal_turns;
        let state = &mut battle.units[owner].equipment_state;
        if state.warrior_goddess_last_turn != turn + 1 {
            state.warrior_goddess_last_turn = turn + 1;
            state.warrior_goddess_expires_turn = turn.saturating_add(2);
        }
    }
}

pub(super) fn speed_bonus_bp(battle: &Battle<'_>, actor: usize) -> u32 {
    let eq = &battle.plan.units[actor].equipment;
    let mut bonus = 0_u32;
    if eq.has_set("set.123", 4) && has_active_memosprite(battle, actor) {
        bonus = bonus.saturating_add(600);
    }
    if eq.has_set("set.125", 4)
        && battle.units[actor].normal_turns
            < battle.units[actor]
                .equipment_state
                .warrior_goddess_expires_turn
    {
        bonus = bonus.saturating_add(600);
    }
    bonus
}

pub(super) fn add_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    add_team_offense_buffs(battle, bonuses, source, context);
    if context.actor == source {
        add_self_offense_buffs(battle, bonuses, source, context);
    }
}

fn add_team_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    let eq = &battle.plan.units[source].equipment;
    let state = &battle.units[source].equipment_state;
    let turn = battle.units[source].normal_turns;
    let is_self_or_memo = belongs_to_owner(battle, source, context.actor);

    if eq.has_set("set.125", 4) && turn < state.warrior_goddess_expires_turn {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(1_500);
    }
    if eq.has_set("set.127", 4) && state.deliverer_active {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_500);
        if is_self_or_memo {
            let max_hp_add = percentage_of(battle.plan.units[source].stats.base_hp, 2_400);
            bonuses.max_hp_flat = bonuses.max_hp_flat.saturating_add(max_hp_add);
        }
    }
    if eq.has_set("set.128", 4)
        && battle.units[context.actor]
            .shields
            .iter()
            .any(|shield| shield.source == source && shield.amount > 0)
    {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(1_500);
    }
    if eq.has_set("set.132", 4) && turn < state.smelter_combust_expires_turn {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_500);
    }

    if is_self_or_memo {
        if eq.has_set("set.124", 4) && state.poet_crit_rate_bp > 0 {
            bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(state.poet_crit_rate_bp);
        }
        if eq.has_set("set.129", 4) && context.kind == DamageKind::Elation {
            let extra = (battle.standalone_punchline / 5).min(10) * 100;
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(1_000 + extra);
        }
    }
}

fn add_self_offense_buffs(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    let eq = &battle.plan.units[source].equipment;
    let state = &battle.units[source].equipment_state;
    let turn = battle.units[source].normal_turns;
    let is_basic = context.kind == DamageKind::Direct && battle.action == Some(Action::Basic);
    if eq.has_set("set.102", 4) && is_basic {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_000);
    }
    if eq.has_set("set.105", 4) && state.champion_stacks > 0 {
        bonuses.attack_bp = bonuses
            .attack_bp
            .saturating_add(u32::from(state.champion_stacks) * 500);
    }
    if eq.has_set("set.107", 4) {
        if context.direct_skill {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_200);
        }
        if state.firesmith_next_fire && context.element == Element::Fire {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_200);
        }
    }
    if eq.has_set("set.108", 4) {
        let mut ignore = 1_000;
        if let Some(enemy) = context.enemy
            && battle.has_weakness(enemy, Element::Quantum)
        {
            ignore += 1_000;
        }
        bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(ignore);
    }
    if eq.has_set("set.112", 4)
        && let Some(enemy) = context.enemy
    {
        if !battle.units[enemy].debuffs.is_empty() {
            bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(1_000);
        }
        if battle.units[enemy].debuffs.iter().any(|d| {
            matches!(
                d.kind,
                DebuffKind::BreakImprisonment | DebuffKind::SkillImprisonment
            )
        }) {
            bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(2_000);
        }
    }
    if eq.has_set("set.113", 4) && turn < state.longevous_expires_turn && state.longevous_stacks > 0
    {
        bonuses.crit_rate_bp = bonuses
            .crit_rate_bp
            .saturating_add(u32::from(state.longevous_stacks) * 800);
    }
    if eq.has_set("set.115", 2) && context.follow_up {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(2_000);
    }
    if eq.has_set("set.115", 4)
        && turn < state.grand_duke_expires_turn
        && state.grand_duke_stacks > 0
    {
        bonuses.attack_bp = bonuses
            .attack_bp
            .saturating_add(u32::from(state.grand_duke_stacks) * 600);
    }
    add_self_offense_buffs_late(battle, bonuses, source, context);
}

fn add_self_offense_buffs_late(
    battle: &Battle<'_>,
    bonuses: &mut OffenseBuffs,
    source: usize,
    context: OffenseContext,
) {
    let eq = &battle.plan.units[source].equipment;
    let state = &battle.units[source].equipment_state;
    let turn = battle.units[source].normal_turns;
    let is_basic = context.kind == DamageKind::Direct && battle.action == Some(Action::Basic);
    if eq.has_set("set.116", 4)
        && let Some(enemy) = context.enemy
    {
        let dots = (battle.units[enemy].skill_dots.len()
            + battle.units[enemy].break_dots.len()
            + battle.units[enemy].shocks.len())
        .min(3) as u32;
        bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(dots * 600);
    }
    if eq.has_set("set.117", 2)
        && let Some(enemy) = context.enemy
    {
        let debuff_count = battle.units[enemy].debuffs.len()
            + battle.units[enemy].skill_dots.len()
            + battle.units[enemy].break_dots.len()
            + battle.units[enemy].shocks.len();
        if debuff_count > 0 {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(1_200);
        }
        if eq.has_set("set.117", 4) {
            let doubled = turn < state.pioneer_doubled_expires_turn;
            if doubled {
                bonuses.crit_rate_bp = bonuses.crit_rate_bp.saturating_add(400);
            }
            let cd = if debuff_count >= 3 {
                1_200
            } else if debuff_count >= 2 {
                800
            } else {
                0
            };
            bonuses.crit_damage_bp =
                bonuses
                    .crit_damage_bp
                    .saturating_add(if doubled { cd * 2 } else { cd });
        }
    }
    if eq.has_set("set.119", 4) && context.break_damage {
        let be = battle.plan.units[source]
            .stats
            .break_effect_bp
            .saturating_add(bonuses.break_effect_bp);
        if be >= 15_000 {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(1_000);
        }
        if context.kind == DamageKind::SuperBreak && be >= 25_000 {
            bonuses.defense_ignore_bp = bonuses.defense_ignore_bp.saturating_add(1_500);
        }
    }
    if eq.has_set("set.120", 4) && context.ultimate && turn < state.valorous_ult_expires_turn {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(3_600);
    }
    if eq.has_set("set.122", 4) {
        if context.direct_skill || context.ultimate {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(2_000);
        }
        if context.direct_skill && state.scholar_next_skill {
            bonuses.damage_bp = bonuses.damage_bp.saturating_add(2_500);
        }
    }
    if eq.has_set("set.130", 4) && state.diviner_crit_rate_bp > 0 {
        bonuses.crit_rate_bp = bonuses
            .crit_rate_bp
            .saturating_add(state.diviner_crit_rate_bp);
    }
    if eq.has_set("set.131", 4)
        && (context.direct_skill || context.ultimate)
        && state.navigator_stacks > 0
    {
        bonuses.damage_bp = bonuses
            .damage_bp
            .saturating_add(u32::from(state.navigator_stacks) * 1_800);
    }
    if eq.has_set("set.132", 4)
        && let Some(enemy) = context.enemy
        && battle.units[enemy]
            .debuffs
            .iter()
            .any(|d| matches!(d.kind, DebuffKind::DefenseDown | DebuffKind::DefenseBug))
    {
        bonuses.crit_damage_bp = bonuses.crit_damage_bp.saturating_add(2_800);
    }
    if eq.has_set("set.134", 4) && is_basic {
        bonuses.damage_bp = bonuses.damage_bp.saturating_add(3_600);
    }
}
