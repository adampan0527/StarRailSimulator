//! Pure stat, modifier, and predicate query hooks for official character kits.

use super::super::super::Battle;
use crate::{
    Action, DamageKind,
    fixture::{Ability, Element, Target},
};

pub(in crate::battle) trait MechanicsStats: Send + Sync {
    fn aha_flat_speed_micros(&self, _battle: &Battle<'_>, _actor: usize) -> u64 {
        0
    }

    fn elation_punchline_bonus(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn ally_defense_ignore_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn certified_banger_duration(&self) -> u32 {
        2
    }

    fn personal_elation_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn elation_from_attack_bp(&self, _attack: u32) -> u32 {
        0
    }

    fn elation_from_crit_damage_bp(&self, _crit_damage_bp: u32) -> u32 {
        0
    }

    fn ally_elation_bp(&self, _battle: &Battle<'_>, _source: usize, _actor: usize) -> u32 {
        0
    }

    fn ally_merrymake_bp(&self, _battle: &Battle<'_>, _source: usize, _actor: usize) -> u32 {
        0
    }

    fn ally_elation_defense_ignore_bp(&self, _battle: &Battle<'_>, _source: usize) -> u32 {
        0
    }

    fn aha_extra_skill_damage_factor_bp(&self) -> u16 {
        10_000
    }

    fn memosprite_true_damage_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _source: usize,
    ) -> u32 {
        0
    }

    fn memosprite_guarantees_critical(&self, _origin: Option<Action>) -> bool {
        false
    }

    fn memosprite_immune_to_enemy_control(&self, _battle: &Battle<'_>, _owner: usize) -> bool {
        false
    }

    fn memosprite_aggro_multiplier_bp(&self) -> u32 {
        10_000
    }

    fn memosprite_has_fixed_zero_speed(&self) -> bool {
        false
    }

    fn memosprite_immune_to_debuffs(&self) -> bool {
        false
    }

    fn memosprite_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _sprite: usize,
        _origin: Option<Action>,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    fn memosprite_resistance_penetration_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _element: Element,
    ) -> u32 {
        0
    }

    fn tracks_active_abilities(&self) -> bool {
        false
    }

    fn memosprite_is_backup(&self) -> bool {
        false
    }

    fn memosprite_uses_owner_max_hp(&self) -> bool {
        false
    }

    fn memosprite_ignores_weakness(&self) -> bool {
        false
    }

    fn observes_sustain_sources(&self) -> bool {
        false
    }

    fn blocks_ally_advance(&self, _battle: &Battle<'_>, _owner: usize, _source: usize) -> bool {
        false
    }

    fn can_use_skill(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        true
    }

    fn can_use_skill_action(&self, battle: &Battle<'_>, actor: usize, _action: Action) -> bool {
        self.can_use_skill(battle, actor)
    }

    fn can_use_basic(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        true
    }

    fn can_ult_while_suspended(&self) -> bool {
        false
    }

    fn energy_storage_multiplier(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        1
    }

    fn can_use_ultimate(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        true
    }

    fn suspends_turn(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        false
    }

    /// An ordinary action can leave the current turn open for another command.
    fn keeps_turn(&self, _action: Action) -> bool {
        false
    }

    /// A turn-ending command can skip ability and combat-action reactions.
    fn ends_turn_without_ability(&self, _action: Action) -> bool {
        false
    }

    /// Evaluated after an action, including its follow-ups and skill point changes.
    fn ends_retained_turn(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        false
    }

    fn taunts_enemy(&self, _battle: &Battle<'_>, _owner: usize, _enemy: usize) -> bool {
        false
    }

    /// Handles a command that only prepares a later action, with no action triggers.
    fn shared_skill_point_cost(&self, _battle: &Battle<'_>, _actor: usize, _action: Action) -> u8 {
        0
    }

    fn observes_enemy_debuffs(&self) -> bool {
        false
    }

    fn resolves_attack_without_effects(&self, _action: Action) -> bool {
        false
    }

    fn tracks_attack_damage(&self) -> bool {
        false
    }

    fn tracks_ally_damage(&self) -> bool {
        false
    }

    fn assisted_damage_comes_from_summon(&self, _battle: &Battle<'_>, _owner: usize) -> bool {
        false
    }

    fn damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Option<Action>,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    fn blast_multiplier_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _action: Option<Action>,
        multiplier_bp: u16,
    ) -> u16 {
        multiplier_bp
    }

    fn random_hit_count(&self, _battle: &Battle<'_>, _actor: usize, base: u8) -> u8 {
        base
    }

    fn aggro_multiplier_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        10_000
    }

    fn defense_ignore_bp(&self, _battle: &Battle<'_>, _actor: usize, _target: usize) -> u32 {
        0
    }

    fn ally_incoming_healing_bonus_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u32 {
        0
    }

    fn max_hp_multiplier_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        10_000
    }

    fn ally_max_hp_bonus(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn memosprite_max_hp_bonus(&self, _battle: &Battle<'_>, _owner: usize, _sprite: usize) -> u32 {
        0
    }

    fn ally_damage_reduction_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u32 {
        0
    }

    fn ally_damage_reduction_bp_for_target(
        &self,
        battle: &Battle<'_>,
        owner: usize,
        _target: usize,
    ) -> u32 {
        self.ally_damage_reduction_bp(battle, owner)
    }

    fn damage_distribution_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u16 {
        0
    }

    // A flat contribution to the same hit's base damage, in damage units times 10,000.

    fn flat_damage_base_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _action: Option<Action>,
        _kind: DamageKind,
    ) -> u64 {
        0
    }

    fn crit_rate_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Option<Action>,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    fn damage_multiplier_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Option<Action>,
        _kind: DamageKind,
        base: u32,
    ) -> u32 {
        base
    }

    fn action_damage_factor_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _action: Option<Action>,
        _kind: DamageKind,
    ) -> u16 {
        10_000
    }

    fn outgoing_damage_factor_bp(&self) -> u32 {
        10_000
    }

    fn effect_hit_rate_aura_bp(&self) -> u32 {
        0
    }

    fn effect_hit_rate_bonus_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn effect_resistance_aura_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _target: usize,
    ) -> u32 {
        0
    }

    fn control_resistance_bp(&self) -> u32 {
        0
    }

    fn immune_to_enemy_control(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        false
    }

    fn incoming_damage_reduction_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _source: usize,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    fn incoming_vulnerability_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _source: usize,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    fn bonus_attack_flat(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn ignores_weakness(&self, _action: Option<Action>, _kind: DamageKind) -> bool {
        false
    }

    fn toughness_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _action: Option<Action>,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    fn ally_toughness_bonus_bp(&self, _battle: &Battle<'_>, _owner: usize, _actor: usize) -> u32 {
        0
    }

    fn off_element_toughness_bp(&self, _battle: &Battle<'_>, _owner: usize, _actor: usize) -> u16 {
        0
    }

    fn ally_break_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _actor: usize,
    ) -> u32 {
        0
    }

    fn observes_weakness_implants(&self) -> bool {
        false
    }

    fn provides_fixed_attack_toughness(&self) -> bool {
        false
    }

    fn can_execute_follow_up(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        true
    }

    fn incoming_healing_bonus_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn break_effect_bonus_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn break_effect_from_attack_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _attack: Option<u32>,
    ) -> u32 {
        0
    }

    fn own_break_vulnerability_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn super_break_multiplier_for_effect(&self, multiplier_bp: u16, _effect_bp: u32) -> u16 {
        multiplier_bp
    }

    /// Critical rate and critical damage provided by the resolved break effect.
    fn ally_break_effect_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _target: usize,
    ) -> u32 {
        0
    }

    fn provides_super_break(&self) -> bool {
        false
    }

    fn allows_unbroken_super_break(&self, _battle: &Battle<'_>, _owner: usize) -> bool {
        false
    }

    fn follow_up_hit_super_break_bp(&self) -> u16 {
        0
    }

    fn super_break_multiplier_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _actor: usize,
        _target: usize,
    ) -> u16 {
        0
    }

    fn damage_bonus_from_break_effect_bp(&self, _break_effect_bp: u32) -> u32 {
        0
    }

    fn attack_bonus_from_break_effect_bp(&self, _break_effect_bp: u32) -> u32 {
        0
    }

    fn ally_speed_bonus_bp(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    /// Flat speed in millionths of one speed point.
    fn ally_flat_speed_micros(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u64 {
        0
    }

    fn speed_bonus_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn crit_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _target: usize,
        _action: Option<Action>,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    /// Extra critical damage from a portion of the already resolved critical rate.
    fn crit_rate_overflow_damage_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _total_crit_rate_bp: u32,
    ) -> u32 {
        0
    }

    fn resistance_penetration_bp(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _element: Element,
    ) -> u32 {
        0
    }

    fn ally_resistance_penetration_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u32 {
        0
    }

    fn energy_regeneration_bonus_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn effect_resistance_bonus_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn ally_attack_bonus_bp(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn ally_target_attack_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _enemy: usize,
    ) -> u32 {
        0
    }

    fn ally_attack_bonus_flat(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn ally_crit_rate_bonus_bp(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn ally_crit_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _target: usize,
    ) -> u32 {
        0
    }

    fn ally_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _target: usize,
        _element: Element,
    ) -> u32 {
        0
    }

    fn defense_is_zero(&self, _battle: &Battle<'_>, _actor: usize) -> bool {
        false
    }

    fn defense_bonus_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        0
    }

    fn scales_with_defense(&self) -> bool {
        false
    }

    fn follow_up_max_hp_multiplier_bp(&self) -> u16 {
        0
    }

    fn crit_rate_from_defense_bp(&self, _defense: u32) -> u32 {
        0
    }

    fn attack_conversion_from_defense_bp(&self) -> u32 {
        0
    }

    fn skill_point_cap_bonus(&self) -> u8 {
        0
    }

    fn tracks_skill_copies(&self) -> bool {
        false
    }

    fn can_copy_skill(&self, _battle: &Battle<'_>, _actor: usize, ability: Ability<'_>) -> bool {
        matches!(ability.target, Target::Enemy | Target::AllEnemies)
            && ability.effects.iter().any(|effect| effect.deals_damage())
    }

    fn ally_skill_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _actor: usize,
    ) -> u32 {
        0
    }

    fn ally_skill_damage_factor_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _actor: usize,
    ) -> u32 {
        0
    }

    fn ally_skill_crit_damage_bp(&self, _battle: &Battle<'_>, _owner: usize, _actor: usize) -> u32 {
        0
    }

    fn ally_skill_defense_ignore_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _actor: usize,
    ) -> u32 {
        0
    }

    fn tracks_action_end_reactions(&self) -> bool {
        false
    }

    fn ally_dot_damage_factor_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u32 {
        10_000
    }

    fn ally_ultimate_damage_factor_bp(&self, _battle: &Battle<'_>, _actor: usize) -> u32 {
        10_000
    }

    fn ally_memosprite_damage_factor_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u32 {
        10_000
    }

    fn ally_dot_damage_bonus_bp(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn ally_target_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _attacker: usize,
        _enemy: usize,
        _kind: DamageKind,
    ) -> u32 {
        0
    }

    fn target_crit_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _enemy: usize,
    ) -> u32 {
        0
    }

    fn ultimate_counts_as_follow_up(&self) -> bool {
        false
    }

    fn grants_ultimate_follow_up(&self) -> bool {
        false
    }

    fn ally_ultimate_damage_bonus_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u32 {
        0
    }

    fn ally_follow_up_damage_bonus_bp(&self) -> u32 {
        0
    }

    fn primary_attack_counts_as_ultimate(&self, action: Action) -> bool {
        action.is_ultimate()
    }

    fn follow_up_counts_as_ultimate(&self, _origin: Option<Action>) -> bool {
        false
    }

    fn ultimate_resistance_penetration_bp(&self) -> u32 {
        0
    }

    fn ultimate_defense_ignore_bp(&self) -> u32 {
        0
    }

    fn primary_attack_counts_as_follow_up(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        action: Action,
    ) -> bool {
        action.is_ultimate() && self.ultimate_counts_as_follow_up()
    }

    fn follow_up_vulnerability_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _enemy: usize,
    ) -> u32 {
        0
    }

    fn follow_up_crit_damage_bonus_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _enemy: usize,
    ) -> u32 {
        0
    }

    fn ultimate_vulnerability_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _target: usize,
    ) -> u32 {
        0
    }

    fn damage_comes_from_summon(
        &self,
        _battle: &Battle<'_>,
        _actor: usize,
        _origin: Option<Action>,
        _kind: DamageKind,
    ) -> bool {
        false
    }

    fn all_resistance_down_bp(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn target_vulnerability_bp(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn target_defense_down_bp(&self, _battle: &Battle<'_>, _owner: usize, _target: usize) -> u32 {
        0
    }

    fn elemental_resistance_down_bp(
        &self,
        _battle: &Battle<'_>,
        _owner: usize,
        _target: usize,
        _element: Element,
    ) -> u32 {
        0
    }

    fn attack_reduction_bp(&self, _battle: &Battle<'_>, _owner: usize, _enemy: usize) -> u32 {
        0
    }

    fn enemy_damage_reduction_bp(&self, _battle: &Battle<'_>, _owner: usize) -> u32 {
        0
    }
}
