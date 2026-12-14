//! Ally support buff types, storage, sustain notifications, and base stat helpers.

mod offense;

use crate::{DamageKind, StatusKind, fixture::Element};

use super::Battle;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AllyBuffKind {
    AttackFlat,
    AttackPercent,
    BreakEffect,
    CritRate,
    CritDamage,
    Elation,
    CritOverflowRatio,
    Damage,
    DamageReduction,
    ResistancePenetration,
    ElementResistancePenetration(Element),
    DefenseIgnore {
        summon: bool,
    },
    DefensePercent,
    EffectResistance,
    MaxHpFlat,
    /// Flat speed in millionths of one speed point.
    SpeedFlat,
    SpeedPercent,
}

#[derive(Clone, Copy)]
pub(super) struct AllyBuff {
    source: usize,
    kind: AllyBuffKind,
    value: u32,
    expires_after_turn: u32,
    effect_id: Option<&'static str>,
}

#[derive(Clone, Default)]
pub(super) struct AstaState {
    pub charge_stacks: u8,
    pub hit_targets: Vec<usize>,
    pub preserve_charge_on_next_turn: bool,
}

#[derive(Clone, Default)]
pub(super) struct BronyaState {
    pub skill_point_ready_at: u32,
    pub follow_up_ready_at: u32,
    pub pending_speed_target: Option<usize>,
}

#[derive(Clone, Default)]
pub(super) struct TingyunState {
    pub benediction_target: Option<usize>,
    pub benediction_expires_after_turn: u32,
    pub benediction_attack_cap: u32,
    pub e2_refund_turn: Option<u32>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct OffenseBuffs {
    pub attack_bp: u32,
    pub attack_flat: u32,
    pub break_effect_bp: u32,
    pub toughness_efficiency_bp: u32,
    pub off_element_toughness_bp: u16,
    pub unbroken_super_break: bool,
    pub fixed_toughness_providers: u8,
    pub break_damage_bonus_bp: u32,
    pub max_hp_flat: u32,
    pub defense_bp: u32,
    pub defense_ignore_bp: u32,
    pub resistance_penetration_bp: u32,
    pub elation_bp: u32,
    pub merrymake_bp: u32,
    pub damage_bp: u32,
    pub skill_damage_factor_bonus_bp: u32,
    pub crit_rate_bp: u32,
    pub crit_damage_bp: u32,
    pub crit_overflow_ratio_bp: u32,
}

#[derive(Clone, Copy)]
pub(super) struct OffenseContext {
    pub actor: usize,
    pub max_hp_source: usize,
    pub enemy: Option<usize>,
    pub element: Element,
    pub kind: DamageKind,
    pub break_damage: bool,
    pub follow_up: bool,
    pub ultimate: bool,
    pub summon: bool,
    pub direct_skill: bool,
}

impl OffenseBuffs {
    fn add(&mut self, buff: Self) {
        self.attack_bp = self.attack_bp.saturating_add(buff.attack_bp);
        self.attack_flat = self.attack_flat.saturating_add(buff.attack_flat);
        self.break_effect_bp = self.break_effect_bp.saturating_add(buff.break_effect_bp);
        self.toughness_efficiency_bp = self
            .toughness_efficiency_bp
            .saturating_add(buff.toughness_efficiency_bp);
        self.off_element_toughness_bp = self
            .off_element_toughness_bp
            .max(buff.off_element_toughness_bp);
        self.unbroken_super_break |= buff.unbroken_super_break;
        self.fixed_toughness_providers |= buff.fixed_toughness_providers;
        self.break_damage_bonus_bp = self
            .break_damage_bonus_bp
            .saturating_add(buff.break_damage_bonus_bp);
        self.max_hp_flat = self.max_hp_flat.saturating_add(buff.max_hp_flat);
        self.defense_bp = self.defense_bp.saturating_add(buff.defense_bp);
        self.defense_ignore_bp = self
            .defense_ignore_bp
            .saturating_add(buff.defense_ignore_bp);
        self.resistance_penetration_bp = self
            .resistance_penetration_bp
            .saturating_add(buff.resistance_penetration_bp);
        self.elation_bp = self.elation_bp.saturating_add(buff.elation_bp);
        self.merrymake_bp = self.merrymake_bp.saturating_add(buff.merrymake_bp);
        self.damage_bp = self.damage_bp.saturating_add(buff.damage_bp);
        self.skill_damage_factor_bonus_bp = self
            .skill_damage_factor_bonus_bp
            .saturating_add(buff.skill_damage_factor_bonus_bp);
        self.crit_rate_bp = self.crit_rate_bp.saturating_add(buff.crit_rate_bp);
        self.crit_damage_bp = self.crit_damage_bp.saturating_add(buff.crit_damage_bp);
        self.crit_overflow_ratio_bp = self
            .crit_overflow_ratio_bp
            .saturating_add(buff.crit_overflow_ratio_bp);
    }
}

impl Battle<'_> {
    pub(in crate::battle) fn notify_ally_sustain(&mut self, source: usize, target: usize) {
        if self.is_party_unit(source) && self.is_party_unit(target) {
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                    && rules.observes_sustain_sources()
                {
                    rules.on_ally_sustain_applied(self, owner, source, target);
                }
            }
        }
        if source != target
            && self.is_party_unit(source)
            && let Some(rules) = self.mechanics(target)
        {
            rules.on_ally_sustain(self, target);
        }
    }

    pub(in crate::battle) fn extend_active_buffs_by_one_turn(&mut self, target: usize) {
        let state = &mut self.units[target];
        for kind in [StatusKind::Shield, StatusKind::SpeedUp] {
            if let Some(status) = &mut state.statuses[kind.index()] {
                status.expires_after_turn = status.expires_after_turn.saturating_add(1);
            }
        }
        for buff in &mut state.ally_buffs {
            buff.expires_after_turn = buff.expires_after_turn.saturating_add(1);
        }
        for shield in &mut state.shields {
            shield.expires_after_turn = shield.expires_after_turn.saturating_add(1);
        }
        if let Some(invigorated) = &mut state.invigoration {
            invigorated.expires_after_turn = invigorated.expires_after_turn.saturating_add(1);
        }
        if let Some(response) = &mut state.lynx_response {
            response.expires_after_turn = response.expires_after_turn.saturating_add(1);
        }
        for heal in &mut state.heals_over_time {
            heal.turns = heal.turns.saturating_add(1);
        }
    }

    pub(in crate::battle) fn apply_ally_buff(
        &mut self,
        source: usize,
        target: usize,
        kind: AllyBuffKind,
        value: u32,
        turns: u32,
    ) {
        self.apply_ally_buff_with_id(source, target, kind, value, turns, None);
    }

    pub(in crate::battle) fn apply_ally_buff_with_id(
        &mut self,
        source: usize,
        target: usize,
        kind: AllyBuffKind,
        value: u32,
        turns: u32,
        effect_id: Option<&'static str>,
    ) {
        if self.units[target].hp == 0
            || (source != target && !self.is_targetable(target))
            || value == 0
            || turns == 0
        {
            return;
        }
        let state = &mut self.units[target];
        let buff = AllyBuff {
            source,
            kind,
            value,
            expires_after_turn: state.normal_turns.saturating_add(turns),
            effect_id,
        };
        if let Some(slot) = state
            .ally_buffs
            .iter_mut()
            .find(|item| item.source == source && item.kind == kind && item.effect_id == effect_id)
        {
            *slot = buff;
        } else {
            state.ally_buffs.push(buff);
        }
    }

    pub(in crate::battle) fn replace_ally_buff(
        &mut self,
        source: usize,
        target: usize,
        kind: AllyBuffKind,
        value: u32,
        turns: u32,
        effect_id: &'static str,
    ) {
        self.units[target].ally_buffs.retain(|buff| {
            buff.source != source || buff.effect_id != Some(effect_id) || buff.kind == kind
        });
        self.apply_ally_buff_with_id(source, target, kind, value, turns, Some(effect_id));
    }

    pub(in crate::battle) fn has_ally_buff(
        &self,
        source: usize,
        target: usize,
        kind: AllyBuffKind,
        effect_id: &'static str,
    ) -> bool {
        self.units[target].ally_buffs.iter().any(|buff| {
            buff.source == source && buff.kind == kind && buff.effect_id == Some(effect_id)
        })
    }

    pub(in crate::battle) fn expire_ally_buffs(&mut self, actor: usize) {
        let state = &mut self.units[actor];
        let completed = state.normal_turns;
        state
            .ally_buffs
            .retain(|buff| buff.expires_after_turn > completed);
        self.units[actor].hp = self.units[actor].hp.min(self.effective_max_hp(actor));
    }

    pub(in crate::battle) fn ally_buff_value(
        &self,
        source: usize,
        target: usize,
        kind: AllyBuffKind,
    ) -> u32 {
        self.units[target]
            .ally_buffs
            .iter()
            .find(|buff| buff.source == source && buff.kind == kind)
            .map_or(0, |buff| buff.value)
    }

    pub(in crate::battle) fn apply_max_hp_increase(
        &mut self,
        source: usize,
        target: usize,
        amount: u32,
        turns: u32,
    ) {
        let before = self.effective_max_hp(target);
        self.apply_ally_buff(source, target, AllyBuffKind::MaxHpFlat, amount, turns);
        let after = self.effective_max_hp(target);
        self.units[target].hp = self.units[target]
            .hp
            .saturating_add(after.saturating_sub(before))
            .min(after);
    }

    pub(in crate::battle) fn effective_max_hp(&self, actor: usize) -> u32 {
        self.effective_max_hp_excluding(actor, None)
    }

    pub(in crate::battle) fn effective_max_hp_excluding(
        &self,
        actor: usize,
        source: Option<usize>,
    ) -> u32 {
        let max_hp = self.units[actor]
            .memosprite_max_hp
            .unwrap_or(self.plan.units[actor].stats.hp)
            .saturating_add(self.ally_buff_total(actor, AllyBuffKind::MaxHpFlat))
            .saturating_add(self.units[actor].as_hoolay_duel_hp_bonus);
        if !self.is_party_unit(actor) {
            let scaled = if self.units[actor].enemy_state.max_hp_scale_bp > 0 {
                percentage_of(max_hp, self.units[actor].enemy_state.max_hp_scale_bp).max(1)
            } else {
                max_hp
            };
            return scaled.saturating_sub(self.units[actor].elation_debt);
        }
        let total = self
            .allies()
            .filter(|&owner| Some(owner) != source)
            .filter_map(|owner| self.mechanics(owner).map(|rules| (owner, rules)))
            .fold(max_hp, |hp, (owner, rules)| {
                let bonus = if self.memosprites().contains(&actor) {
                    rules.memosprite_max_hp_bonus(self, owner, actor)
                } else {
                    rules.ally_max_hp_bonus(self, owner, actor)
                };
                hp.saturating_add(bonus)
            });
        let scaled = percentage_of(total, self.max_hp_multiplier_bp(actor));
        let siphon_bp = self
            .prana_siphon_reduction_bp(actor)
            .saturating_add(self.eater_dirty_hp_ratio_bp(actor))
            .min(9_000);
        if siphon_bp > 0 {
            percentage_of(scaled, 10_000 - siphon_bp).max(1)
        } else {
            scaled
        }
    }

    pub(in crate::battle) fn max_hp_multiplier_bp(&self, actor: usize) -> u32 {
        self.mechanics(actor)
            .map_or(10_000, |rules| rules.max_hp_multiplier_bp(self, actor))
    }

    pub(in crate::battle) fn ally_buff_total(&self, actor: usize, kind: AllyBuffKind) -> u32 {
        self.units[actor]
            .ally_buffs
            .iter()
            .filter(|buff| buff.kind == kind)
            .map(|buff| buff.value)
            .fold(0, u32::saturating_add)
    }

    pub(in crate::battle) fn support_damage_reduction_bp(&self, actor: usize) -> u32 {
        self.ally_buff_total(actor, AllyBuffKind::DamageReduction)
    }

    pub(in crate::battle) fn support_speed(&self, actor: usize) -> (u64, u64) {
        let buff_speed = (
            u64::from(self.ally_buff_total(actor, AllyBuffKind::SpeedFlat)),
            u64::from(self.ally_buff_total(actor, AllyBuffKind::SpeedPercent))
                .saturating_add(u64::from(self.units[actor].deadlock_speed_bp))
                .saturating_add(u64::from(self.equipment_speed_bonus_bp(actor))),
        );
        self.allies()
            .filter(|&owner| self.units[owner].hp > 0)
            .filter_map(|owner| self.mechanics(owner).map(|rules| (owner, rules)))
            .fold(buff_speed, |(flat, ratio), (owner, rules)| {
                (
                    flat + rules.ally_flat_speed_micros(self, owner, actor),
                    ratio + u64::from(rules.ally_speed_bonus_bp(self, owner, actor)),
                )
            })
    }

    pub(in crate::battle) fn support_break_effect(&self, actor: usize) -> u32 {
        let buffs = self.ally_buff_total(actor, AllyBuffKind::BreakEffect);
        if !self.allies().contains(&actor) {
            return buffs;
        }
        self.allies()
            .filter(|&owner| self.is_targetable(owner))
            .filter_map(|owner| self.mechanics(owner).map(|rules| (owner, rules)))
            .fold(buffs, |total, (owner, rules)| {
                total.saturating_add(rules.ally_break_effect_bonus_bp(self, owner, actor))
            })
    }

    pub(in crate::battle) fn effective_break_effect(&self, actor: usize) -> u32 {
        let own_bonus = self.mechanics(actor).map_or(0, |rules| {
            rules
                .break_effect_bonus_bp(self, actor)
                .saturating_add(rules.break_effect_from_attack_bp(self, actor, None))
        });
        self.plan.units[actor]
            .stats
            .break_effect_bp
            .saturating_add(own_bonus)
            .saturating_add(self.support_break_effect(actor))
    }

    pub(in crate::battle) fn support_effect_resistance(&self, actor: usize) -> u32 {
        self.ally_buff_total(actor, AllyBuffKind::EffectResistance)
    }
}

pub(super) fn percentage_of(value: u32, bp: u32) -> u32 {
    let scaled = u64::from(value) * u64::from(bp) / 10_000;
    u32::try_from(scaled).unwrap_or(u32::MAX)
}
