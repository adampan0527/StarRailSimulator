//! Phainon's territory transformation, calamity, and verdict resolution.

use crate::{Action, EventKind, StatusKind};

use super::{
    super::{
        super::{
            Battle,
            support::{AllyBuffKind, percentage_of},
        },
        cyrene,
    },
    CORE_CAP, FORM, PHYSICAL, Phainon, living_enemies, transformed,
};

impl Phainon {
    pub(super) fn enter(&self, battle: &mut Battle<'_>, actor: usize) {
        let opening_gauge = battle.units[actor].gauge_quanta;
        let before_hp = battle.effective_max_hp(actor);
        if let Some(interrupted) = battle.interrupted_turn_actor() {
            battle.close_turn_before_suspension(interrupted);
        }
        if let Some(current) = battle.ordinary_actor {
            battle.extend_active_buffs_by_one_turn(current);
            battle.close_turn_before_suspension(current);
            battle.reset_gauge(current);
        }
        let overflow = battle.units[actor]
            .phainon_state
            .coreflame
            .saturating_sub(CORE_CAP);
        let cyrene_crit_bonus = cyrene::active_ode_parameters(battle, actor, FORM)
            .map_or(0, |(_, values)| {
                overflow.saturating_mul(values[4]).min(values[5])
            });
        let state = &mut battle.units[actor].phainon_state;
        state.saved_coreflame = overflow;
        state.cyrene_crit_damage_bp = cyrene_crit_bonus;
        state.remaining_turns = self.countdown_turns;
        Self::set_coreflame(battle, actor, 0);
        Self::set_scourge(battle, actor, self.starting_scourge);
        battle.territory_owner = Some(actor);
        battle.cleanse_crowd_control(actor, actor);
        let hp_increase = battle.effective_max_hp(actor).saturating_sub(before_hp);
        battle.units[actor].hp = battle.units[actor].hp.saturating_add(hp_increase);
        if self.eidolon >= 1 {
            battle.apply_ally_buff_with_id(
                actor,
                actor,
                AllyBuffKind::CritDamage,
                5_000,
                3,
                Some("phainon.e1"),
            );
        }
        self.schedule(battle, actor, opening_gauge);
        battle.emit(
            EventKind::StatusApplied(StatusKind::Khaslana),
            Some(actor),
            Some(actor),
        );
    }

    fn exit(&self, battle: &mut Battle<'_>, actor: usize) {
        battle.units[actor].countdown = None;
        battle.territory_owner = None;
        battle.cancel_queued_extra_turn(actor);
        let state = &mut battle.units[actor].phainon_state;
        state.remaining_turns = 0;
        state.soulscorch = 0;
        let carry = std::mem::take(&mut state.saved_coreflame);
        Self::set_scourge(battle, actor, 0);
        self.gain_coreflame(
            battle,
            actor,
            carry.saturating_add(3 * u32::from(self.oblivion)),
        );
        let cap = battle.effective_max_hp(actor);
        battle.units[actor].hp = battle.units[actor].hp.min(cap);
        for ally in battle
            .party_units()
            .filter(|&ally| battle.is_targetable(ally))
            .collect::<Vec<_>>()
        {
            battle.apply_ally_buff(
                actor,
                ally,
                AllyBuffKind::SpeedPercent,
                self.exit_speed_bp,
                1,
            );
        }
        self.stack_valor(battle, actor);
        battle.emit(
            EventKind::StatusExpired(StatusKind::Khaslana),
            Some(actor),
            Some(actor),
        );
    }

    pub(super) fn stack_valor(&self, battle: &mut Battle<'_>, actor: usize) {
        if self.valor {
            let value = &mut battle.units[actor].phainon_state.valor_stacks;
            *value = (*value + 1).min(2);
        }
    }

    pub(super) fn heal(&self, battle: &mut Battle<'_>, actor: usize, ratio_bp: u32) {
        let amount = percentage_of(battle.effective_max_hp(actor), ratio_bp);
        battle.heal_unit(actor, actor, amount);
    }

    fn damage_split(&self, battle: &mut Battle<'_>, actor: usize, total_bp: u32, ultimate: bool) {
        let targets = living_enemies(battle);
        let Ok(count) = u32::try_from(targets.len()) else {
            return;
        };
        if count == 0 {
            return;
        }
        for (index, target) in targets.into_iter().enumerate() {
            let damage_bp = total_bp / count + u32::from((index as u32) < total_bp % count);
            if ultimate {
                battle.final_hit(actor, target, PHYSICAL, damage_bp, 20);
            } else {
                battle.attack_hit(actor, target, PHYSICAL, damage_bp as u16, 20);
            }
        }
    }

    pub(super) fn last_hit(&self, battle: &mut Battle<'_>, actor: usize, early: bool) {
        let remaining = u32::from(battle.units[actor].phainon_state.remaining_turns);
        let scale = if early {
            10_000_u32.saturating_sub(remaining * self.early_penalty_bp)
        } else {
            10_000
        };
        let debuffs = battle.begin_debuff_action();
        battle.begin_attack();
        let previous = battle.action.replace(Action::Ultimate);
        battle.emit(EventKind::Action(Action::Ultimate), Some(actor), None);
        self.damage_split(battle, actor, percentage_of(self.final_hit_bp, scale), true);
        battle.notify_attack(actor, Action::Ultimate, None);
        battle.action = previous;
        battle.finish_debuff_action(actor, debuffs);
        battle.resolve_follow_ups();
        self.exit(battle, actor);
    }

    pub(super) fn calamity(&self, battle: &mut Battle<'_>, actor: usize) {
        Self::gain_scourge(battle, actor, living_enemies(battle).len() as u8);
        battle.units[actor].phainon_state.soulscorch = 1 + 4 * u8::from(self.eidolon >= 4);
        let actions = battle.immediately_act_enemies(actor);
        if !transformed(battle, actor) {
            return;
        }
        let state = &mut battle.units[actor].phainon_state;
        let layers = std::mem::take(&mut state.soulscorch).saturating_add(actions);
        let multiplier = 10_000 + self.soulscorch_factor_bp * u32::from(layers);
        battle.begin_attack();
        for target in living_enemies(battle) {
            battle.attack_hit(
                actor,
                target,
                PHYSICAL,
                percentage_of(self.calamity_aoe_bp, multiplier) as u16,
                5,
            );
        }
        for _ in 0..self.calamity_bounces {
            let Some(target) = battle.random_living_enemy() else {
                break;
            };
            battle.attack_hit(
                actor,
                target,
                PHYSICAL,
                percentage_of(self.calamity_bounce_bp, multiplier) as u16,
                10,
            );
        }
        battle.notify_attack(actor, Action::Skill, None);
        battle.resolve_follow_ups();
        self.heal(battle, actor, self.post_attack_heal_bp);
    }

    pub(super) fn verdict(&self, battle: &mut Battle<'_>, actor: usize, copied: bool) {
        let cost = battle.units[actor]
            .phainon_state
            .scourge
            .min(self.verdict_full_cost);
        if !copied {
            let remaining = battle.units[actor].phainon_state.scourge - cost;
            Self::set_scourge(battle, actor, remaining);
        }
        while battle.cleanse_one(actor, actor) {}
        battle.units[actor].phainon_state.verdict_damage = (self.eidolon >= 6).then_some(0);
        for hit in 0..u16::from(cost * self.verdict_bounces_per_scourge) {
            let Some(target) = battle.random_living_enemy() else {
                break;
            };
            // The source row assigns ten thirds of a toughness point per bounce.
            let toughness = ((hit + 1) * 10 / 3) - (hit * 10 / 3);
            battle.attack_hit(actor, target, PHYSICAL, self.verdict_bounce_bp, toughness);
        }
        if cost == self.verdict_full_cost {
            self.damage_split(battle, actor, self.verdict_aoe_bp, false);
            if !copied && self.eidolon >= 2 {
                battle.queue_extra_turn(actor);
            }
        }
        let tally = battle.units[actor].phainon_state.verdict_damage.take();
        if let Some(tally) = tally
            && let Some(target) = battle
                .enemies()
                .filter(|&target| battle.is_targetable(target))
                .max_by_key(|&target| (battle.units[target].hp, std::cmp::Reverse(target)))
        {
            let amount = (tally.saturating_mul(36) / 100).min(u64::from(u32::MAX)) as u32;
            battle.true_damage(actor, target, Action::EnhancedSkill, amount, Vec::new());
        }
        battle.notify_attack(actor, Action::EnhancedSkill, None);
        battle.resolve_follow_ups();
        self.heal(battle, actor, self.post_attack_heal_bp);
    }
}

impl Phainon {
    pub(super) fn observe_defeat(&self, battle: &mut Battle<'_>, actor: usize) {
        let state = &mut battle.units[actor].phainon_state;
        state.defeated_enemies = (state.defeated_enemies + 1).min(12);
        let speed = self.countdown_speed(battle, actor);
        if let Some(countdown) = &mut battle.units[actor].countdown {
            countdown.speed_micros = speed;
        }
    }
}
