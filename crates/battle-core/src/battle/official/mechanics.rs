//! Combat lifecycle and action hooks for official character kits.

mod stats;

use std::ops::RangeInclusive;

pub(in crate::battle) use stats::MechanicsStats;

use super::super::{
    Battle, elation,
    periodic::{DotEvent, SpecialDotTrigger},
    resolve::DamageTargetAura,
};
use super::types::{MemospriteProfile, OfficialAbility};
use crate::{
    Action, DamageKind,
    fixture::{Ability, Element},
};

pub(in crate::battle) trait Mechanics: MechanicsStats + Send + Sync {
    fn elation_participant(&self) -> Option<u16> {
        None
    }

    fn aha_base_speed_micros(&self, _battle: &Battle<'_>, _actor: usize) -> Option<u64> {
        None
    }

    fn elation_ascension(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
    ) -> Option<elation::ElationAscension> {
        None
    }

    fn on_punchline_changed(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn on_punchline_gained(&self, _battle: &mut Battle<'_>, _actor: usize, _points: u32) {}

    fn on_certified_banger_gained(&self, _battle: &mut Battle<'_>, _actor: usize, _points: u32) {}

    fn on_aha_instant_ending(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _natural: bool,
        _skill_damage_factor_bp: u16,
    ) {
    }

    fn elation_debt(&self) -> Option<elation::ElationDebt> {
        None
    }

    fn permanent_banger_cap(&self, _battle: &Battle<'_>) -> Option<u32> {
        None
    }

    fn after_granted_extra_turn_start(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
    ) {
    }

    fn after_granted_extra_turn_end(&self, _battle: &mut Battle<'_>, _owner: usize) {}

    fn absorb_ally_damage(&self, _battle: &mut Battle<'_>, _owner: usize, _damage: u32) -> u32 {
        0
    }

    fn on_elation_skill(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _instant: elation::AhaInstant,
    ) {
    }

    fn on_elation_skill_from(
        &self,
        battle: &mut Battle<'_>,
        actor: usize,
        instant: elation::AhaInstant,
        _source: elation::ElationSkillSource,
    ) {
        self.on_elation_skill(battle, actor, instant);
    }

    fn on_aha_instant_finished(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn on_endgame_technique(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn on_banger_gained(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _recipient: usize,
        _amount: u32,
    ) {
    }

    fn on_banger_expired(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _recipient: usize,
        _amount: u32,
    ) {
    }

    fn on_energy_gained(&self, _battle: &mut Battle<'_>, _actor: usize, _milli: u32) {}

    fn memosprite_profile(&self, _master: crate::fixture::Stats) -> Option<MemospriteProfile> {
        None
    }

    fn on_memosprite_departed(&self, _battle: &mut Battle<'_>, _owner: usize, _sprite: usize) {}

    fn on_memosprite_turn_finished(&self, _battle: &mut Battle<'_>, _owner: usize, _sprite: usize) {
    }

    fn on_ally_energy_restored(&self, _battle: &mut Battle<'_>, _owner: usize, _amount_milli: u32) {
    }

    fn on_active_ability(&self, _battle: &mut Battle<'_>, _owner: usize, _actor: usize) {}

    fn on_countdown_turn(&self, _battle: &mut Battle<'_>, _owner: usize) {}

    fn on_external_energy(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn on_energy_overflow(&self, _battle: &mut Battle<'_>, _actor: usize, _amount_milli: u32) {}

    fn on_ally_sustain_applied(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _target: usize,
    ) {
    }

    fn on_ally_sustain(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn on_enemy_targeted(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    /// Lower bound is both the charge threshold and the energy consumed.
    fn ultimate_energy_range(&self, _action: Action) -> Option<RangeInclusive<u32>> {
        None
    }

    fn alternate_ultimate_resource_ready(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
    ) -> Option<bool> {
        None
    }

    fn activate_special_ultimate(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn cyrene_ode_applied(
        &self,
        _battle: &mut Battle<'_>,
        _source: usize,
        _actor: usize,
        _parameters: [u32; 4],
    ) {
    }

    fn cyrene_ode_parameters(&self, _form: &str) -> Option<[u32; 8]> {
        None
    }

    /// Suppresses scheduling and commands without preventing other units targeting the actor.
    fn forced_action_target(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _action: Action,
    ) -> Option<usize> {
        None
    }

    fn prepare_automatic_action(&self, _battle: &mut Battle<'_>, _actor: usize) -> Option<Action> {
        None
    }

    fn prepare_action(&self, _battle: &mut Battle<'_>, _actor: usize, _action: Action) -> bool {
        false
    }

    /// Payment made by the character's own mechanic after the command is validated.
    fn ability_override(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _action: Action,
    ) -> Option<&OfficialAbility> {
        None
    }

    fn resolve_special_attack(&self, _battle: &mut Battle<'_>, _actor: usize, _target: usize) {}

    fn attack_source(
        &self,
        _battle: &Battle<'_>,
        actor: usize,
        _action: Action,
        _ability: Ability<'_>,
    ) -> usize {
        actor
    }

    fn on_enemy_debuffs_applied(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _targets: &[usize],
    ) {
    }

    fn on_battle_start(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn assist_skill_priority(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _actor: usize,
    ) -> Option<u8> {
        None
    }

    fn on_assist_skill(&self, _battle: &mut Battle<'_>, _owner: usize, _actor: usize) {}

    fn on_ally_damage(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _target: usize,
        _kind: DamageKind,
        _amount: u32,
    ) {
    }

    fn after_ally_attack_damage(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _origin: Action,
        _damage: u64,
    ) {
    }

    fn on_summon_turn(&self, _battle: &mut Battle<'_>, _owner: usize) {}

    fn summon_holder(&self, _battle: &Battle<'_>, owner: usize) -> usize {
        owner
    }

    fn before_action(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _action: Action,
        _target: Option<usize>,
    ) {
    }

    fn after_action(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _action: Action,
        _target: Option<usize>,
    ) {
    }

    fn before_attack_hit(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Action,
    ) {
    }

    fn after_attack_hit(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Action,
        _hp_before: u32,
    ) {
    }

    fn after_attack(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _crossed_half: &[usize],
        _origin: Action,
    ) {
    }

    fn capture_ultimate_damage(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _amount: u32,
        _assists: &[(usize, u32)],
    ) {
    }

    fn on_triggered_skill(&self, _battle: &mut Battle<'_>, _actor: usize, _target: usize) {}

    fn after_defeat(&self, _battle: &mut Battle<'_>, _actor: usize, _target: usize) {}

    fn on_enemy_defeat(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _killer: usize,
        _target: usize,
    ) {
    }

    fn on_ally_defeat(&self, _battle: &mut Battle<'_>, _owner: usize) {}

    fn on_defeated(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn after_enemy_action(&self, _battle: &mut Battle<'_>, _owner: usize) {}

    fn record_team_hp_loss(&self, _battle: &mut Battle<'_>, _owner: usize, _hp_lost: u32) {}

    fn on_party_hp_lost(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _target: usize,
        _amount: u32,
        _received_attack: Option<u32>,
    ) {
    }

    fn absorb_fatal_hp_overflow(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _target: usize,
        _overflow: u32,
    ) -> bool {
        false
    }

    fn on_party_healed(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _target: usize,
        _amount: u32,
    ) {
    }

    fn block_enemy_control(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _attacker: usize,
        _target: usize,
    ) -> bool {
        false
    }

    fn prevent_team_defeat(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _attacker: usize,
        _target: usize,
    ) -> bool {
        false
    }

    fn on_ally_targeted(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _action: Action,
    ) {
    }

    fn heal_over_time(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _origin: Action,
    ) {
    }

    fn after_enemy_attack(&self, _battle: &mut Battle<'_>, _target: usize) {}

    fn after_critical_hit(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Action,
    ) {
    }

    fn additional_debuff_count(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _target: usize,
    ) -> usize {
        0
    }

    fn prevent_debuff(&self, _battle: &mut Battle<'_>, _actor: usize) -> bool {
        false
    }

    fn on_extra_turn_start(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn on_ally_turn_opening(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _extra: bool,
    ) {
    }

    fn on_turn_start(&self, _battle: &mut Battle<'_>, _owner: usize, _actor: usize) {}

    fn before_enemy_attack_seen(&self, _battle: &mut Battle<'_>, _owner: usize, _target: usize) {}

    fn after_enemy_attack_seen(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _attacker: usize,
        _target: usize,
        _was_shielded: bool,
    ) {
    }

    fn after_skill_freeze_ended(&self, _battle: &mut Battle<'_>, _owner: usize, _target: usize) {}

    fn prevent_defeat(&self, _battle: &mut Battle<'_>, _owner: usize) -> bool {
        false
    }

    fn prevent_ally_defeat(&self, _battle: &mut Battle<'_>, _owner: usize, _target: usize) -> bool {
        false
    }

    fn on_weakness_break(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _target: usize,
        _origin: Action,
    ) {
    }

    fn alternate_weakness(&self, _battle: &Battle<'_>, _actor: usize) -> Option<Element> {
        None
    }

    fn on_ally_first_attack_hit(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _target: usize,
    ) {
    }

    fn prevent_toughness_recovery(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _target: usize,
    ) -> bool {
        false
    }

    fn on_toughness_reduced(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _amount: u16,
    ) {
    }

    fn on_attack_finished(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _origin: Action,
    ) {
    }

    fn on_weakness_implanted(&self, _battle: &mut Battle<'_>, _owner: usize, _source: usize) {}

    fn before_super_breaks(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _origin: Action,
    ) {
    }

    fn on_ally_attack(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _source: usize,
        _origin: Action,
        _primary_target: Option<usize>,
    ) {
    }

    fn on_attack_target(&self, _battle: &mut Battle<'_>, _owner: usize, _target: usize) {}

    fn on_joint_follow_up_finished(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _partner: usize,
        _resolved: bool,
    ) {
    }

    fn on_first_attack_hit(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _target: usize,
        _primary: bool,
        _follow_up: bool,
    ) {
    }

    fn after_follow_up_hit(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _origin: Action,
    ) {
    }

    fn special_follow_up_target(&self, _battle: &Battle<'_>, _actor: usize) -> Option<usize> {
        None
    }

    fn resolve_special_follow_up(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _origin: Action,
    ) {
    }

    fn before_follow_up(&self, _battle: &mut Battle<'_>, _actor: usize) {}

    fn after_follow_up(&self, _battle: &mut Battle<'_>, _actor: usize, _origin: Action) {}

    fn after_hp_loss(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _source: usize,
        _hp_lost: u32,
    ) {
    }

    fn after_hp_spent(&self, _battle: &mut Battle<'_>, _actor: usize, _amount: u32) {}

    fn after_healing(&self, _battle: &mut Battle<'_>, _target: usize, _restored: u32) {}

    fn after_ally_hp_loss(&self, _battle: &mut Battle<'_>, _owner: usize, _target: usize) {}

    /// Positive incoming damage (including absorption) or actual voluntary HP consumption.
    /// Incoming hits from one attack share an index so observers can count the recipient once.
    fn on_ally_health_event(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _target: usize,
        _attack_index: Option<u32>,
    ) {
    }

    fn after_non_primary_critical_hit(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Action,
        _kind: DamageKind,
    ) {
    }

    fn crit_from_break_effect_bp(&self, _break_effect_bp: u32) -> (u32, u32) {
        (0, 0)
    }

    fn after_ordinary_turn(&self, _battle: &mut Battle<'_>, _owner: usize, _actor: usize) {}

    fn after_battle_turn(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _extra: bool,
    ) {
    }

    fn on_ally_energy_full(&self, _battle: &mut Battle<'_>, _owner: usize, _actor: usize) {}

    fn on_ally_skill_points_restored(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _points: u8,
    ) {
    }

    fn on_ally_skill_points_spent(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _points: u8,
    ) {
    }

    /// Actual team skill points paid, excluding character-specific substitutes.
    fn on_ally_shared_skill_points_spent(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _points: u8,
    ) {
    }

    fn before_ally_action(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _target: Option<usize>,
        _ability: Ability<'_>,
    ) {
    }

    fn before_ally_skill_copy(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _target: Option<usize>,
        _ability: Ability<'_>,
    ) {
    }

    fn resolve_copied_skill(
        &self,
        _battle: &mut Battle<'_>,
        _actor: usize,
        _target: Option<usize>,
    ) -> bool {
        false
    }

    fn on_ally_action_finished(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _action: Action,
    ) {
    }

    /// Reports energy actually paid. Alternate ultimate resources use a cost of zero.
    fn on_ally_ultimate_started(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _actor: usize,
        _cost_milli: u32,
    ) {
    }

    fn on_unit_action_finished(&self, _battle: &mut Battle<'_>, _owner: usize, _actor: usize) {}

    fn react_to_action_end(&self, _battle: &mut Battle<'_>, _owner: usize, _actor: usize) {}

    fn dpr_priority(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _action: Action,
        _target: Option<usize>,
    ) -> Option<u8> {
        None
    }

    fn on_enemy_dot_damage(&self, _battle: &mut Battle<'_>, _owner: usize, _event: DotEvent) {}

    fn on_dot_batch_finished(&self, _battle: &mut Battle<'_>, _owner: usize) {}

    fn on_enemy_turn_opening(&self, _battle: &mut Battle<'_>, _owner: usize, _target: usize) {}

    fn trigger_special_dot(
        &self,
        _battle: &mut Battle<'_>,
        _owner: usize,
        _target: usize,
        _trigger: SpecialDotTrigger,
    ) {
    }

    fn on_enemy_turn_start(&self, _battle: &mut Battle<'_>, _owner: usize, _target: usize) {}

    fn on_wave_start(&self, _battle: &mut Battle<'_>, _owner: usize) {}

    fn damage_target_aura(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _attacker: usize,
    ) -> DamageTargetAura {
        DamageTargetAura::default()
    }
}
