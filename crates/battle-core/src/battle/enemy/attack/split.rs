//! Official enemy multi-segment split attack resolvers.

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::enemy::EnemyOnHit;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

impl Battle<'_> {
    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_ratio_split_single(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_ratios_bp: &[u16],
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    ) {
        let was_shielded = self.shield_amount(target) > 0;
        if let Some(rules) = self.mechanics(target) {
            rules.on_enemy_targeted(self, target);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(target));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, target);
            }
        }
        let mut total_sp = 0_u32;
        for &ratio_bp in hit_ratios_bp {
            if self.units[target].hp == 0 {
                break;
            }
            let mult = percentage_of(total_multiplier_bp, u32::from(ratio_bp));
            let sp = percentage_of(total_sp_hit_milli, u32::from(ratio_bp));
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(sp);
        }
        self.apply_enemy_post_hit_effects(actor, target, on_hit);
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
        if self.units[energy_recipient].hp > 0 && total_sp > 0 {
            self.gain_energy(actor, energy_recipient, total_sp);
        }
        if self.units[target].hp > 0
            && let Some(mechanics) = self.mechanics(target)
        {
            mechanics.after_enemy_attack(self, target);
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_split_aoe(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[usize],
        element: Element,
        hit_ratios_bp: &[u16],
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
        on_hit: Option<EnemyOnHit>,
    ) {
        let shielded: Vec<_> = targets
            .iter()
            .map(|&unit| (unit, self.shield_amount(unit) > 0, 0_u32))
            .collect();
        let mut hit_records = shielded;
        if let Some(rules) = self.mechanics(primary) {
            rules.on_enemy_targeted(self, primary);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, primary);
            }
        }
        for &ratio_bp in hit_ratios_bp {
            let mult = percentage_of(total_multiplier_bp, u32::from(ratio_bp));
            let sp = percentage_of(total_sp_hit_milli, u32::from(ratio_bp));
            for (target, _, total_sp) in &mut hit_records {
                if self.units[*target].hp == 0 {
                    continue;
                }
                self.strike(
                    actor,
                    *target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: mult,
                        toughness: 0,
                        origin: None,
                        scale: DamageScale::Attack,
                    },
                );
                *total_sp = total_sp.saturating_add(sp);
            }
        }
        for &(target, _, _) in &hit_records {
            self.apply_enemy_post_hit_effects(actor, target, on_hit);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (target, was_shielded, total_sp) in hit_records {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                self.gain_energy(actor, energy_recipient, total_sp);
            }
            if self.units[target].hp > 0
                && let Some(mechanics) = self.mechanics(target)
            {
                mechanics.after_enemy_attack(self, target);
            }
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
                }
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_split_single(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        splits_bp: &[u16],
        multiplier_bp: u32,
        sp_hit_milli: u32,
        clear_enhanced_after: bool,
        set_overheat_after: bool,
        on_final_hit: Option<EnemyOnHit>,
    ) {
        let was_shielded = self.shield_amount(target) > 0;
        if let Some(rules) = self.mechanics(target) {
            rules.on_enemy_targeted(self, target);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(target));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, target);
            }
        }
        let mut total_sp = 0_u32;
        for &split in splits_bp {
            if self.units[target].hp == 0 {
                break;
            }
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: hit_mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(hit_sp);
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, on_final_hit);
        if clear_enhanced_after {
            let state = &mut self.units[actor].enemy_state;
            let had_enhanced = state.enhanced_state || state.enhanced_damage_bonus_bp > 0;
            state.enhanced_state = false;
            state.enhanced_damage_bonus_bp = 0;
            if had_enhanced {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
        }
        if set_overheat_after {
            self.units[actor].enemy_state.aux_flag = true;
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
        if self.units[energy_recipient].hp > 0 && total_sp > 0 {
            self.gain_energy(actor, energy_recipient, total_sp);
        }
        if self.units[target].hp > 0
            && let Some(mechanics) = self.mechanics(target)
        {
            mechanics.after_enemy_attack(self, target);
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_split_all(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[usize],
        element: Element,
        hit_count: u8,
        per_hit_split_bp: u16,
        final_hit_split_bp: u16,
        multiplier_bp: u32,
        sp_hit_milli: u32,
        clear_enhanced_after: bool,
    ) {
        let mut hit_records: Vec<_> = targets
            .iter()
            .map(|&target| (target, self.shield_amount(target) > 0, 0_u32))
            .collect();
        for &target in targets {
            if let Some(rules) = self.mechanics(target) {
                rules.on_enemy_targeted(self, target);
            }
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for &target in targets {
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.before_enemy_attack_seen(self, owner, target);
                }
            }
        }
        for step in 0..hit_count {
            let split = if step + 1 == hit_count {
                final_hit_split_bp
            } else {
                per_hit_split_bp
            };
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            for (target, _, total_sp) in &mut hit_records {
                if self.units[*target].hp == 0 {
                    continue;
                }
                self.strike(
                    actor,
                    *target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: hit_mult,
                        toughness: 0,
                        origin: None,
                        scale: DamageScale::Attack,
                    },
                );
                *total_sp = total_sp.saturating_add(hit_sp);
            }
        }
        for &(target, _, _) in &hit_records {
            self.on_ally_attacked_by_enemy(target);
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        if clear_enhanced_after {
            let state = &mut self.units[actor].enemy_state;
            let had_enhanced = std::mem::replace(&mut state.enhanced_state, false);
            if had_enhanced {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (target, was_shielded, total_sp) in hit_records {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                self.gain_energy(actor, energy_recipient, total_sp);
            }
            if self.units[target].hp > 0
                && let Some(mechanics) = self.mechanics(target)
            {
                mechanics.after_enemy_attack(self, target);
            }
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
                }
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        self.trigger_supporting_fire(actor, primary);
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn resolve_official_enemy_split_single_tail(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_count: u8,
        per_hit_split_bp: u16,
        final_hit_split_bp: u16,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        let was_shielded = self.shield_amount(target) > 0;
        if let Some(rules) = self.mechanics(target) {
            rules.on_enemy_targeted(self, target);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(target));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, target);
            }
        }
        let mut total_sp = 0_u32;
        for step in 0..hit_count {
            if self.units[target].hp == 0 {
                break;
            }
            let split = if step + 1 == hit_count {
                final_hit_split_bp
            } else {
                per_hit_split_bp
            };
            let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                .unwrap_or(u32::MAX);
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: hit_mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(hit_sp);
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, None);
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
        if self.units[energy_recipient].hp > 0 && total_sp > 0 {
            self.gain_energy(actor, energy_recipient, total_sp);
        }
        if self.units[target].hp > 0
            && let Some(mechanics) = self.mechanics(target)
        {
            mechanics.after_enemy_attack(self, target);
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
        self.trigger_supporting_fire(actor, target);
        if self.enemies().contains(&actor) && self.is_party_unit(target) {
            self.trigger_kafka_pursuit_on_target(target, Some(actor));
        }
    }

    pub(in crate::battle) fn resolve_official_enemy_split_blast(
        &mut self,
        actor: usize,
        primary: usize,
        targets: &[(usize, u32, u32)],
        element: Element,
        splits_bp: &[u16],
    ) {
        let mut records: Vec<(usize, bool, u32)> = targets
            .iter()
            .map(|&(target, _, _)| (target, self.shield_amount(target) > 0, 0_u32))
            .collect();
        for &(target, _, _) in targets {
            if let Some(rules) = self.mechanics(target) {
                rules.on_enemy_targeted(self, target);
            }
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(primary));
        self.enemy_action = Some(actor);
        for &(target, _, _) in targets {
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.before_enemy_attack_seen(self, owner, target);
                }
            }
        }
        for &split in splits_bp {
            for (slot, &(target, multiplier_bp, sp_hit_milli)) in targets.iter().enumerate() {
                if self.units[target].hp == 0 {
                    continue;
                }
                let hit_mult = u32::try_from(u64::from(multiplier_bp) * u64::from(split) / 10_000)
                    .unwrap_or(u32::MAX);
                let hit_sp = u32::try_from(u64::from(sp_hit_milli) * u64::from(split) / 10_000)
                    .unwrap_or(u32::MAX);
                self.strike(
                    actor,
                    target,
                    DamageKind::Direct,
                    Hit {
                        element,
                        multiplier_bp: hit_mult,
                        toughness: 0,
                        origin: None,
                        scale: DamageScale::Attack,
                    },
                );
                records[slot].2 = records[slot].2.saturating_add(hit_sp);
            }
        }
        for &(target, _, _) in targets {
            self.on_ally_attacked_by_enemy(target);
            self.apply_enemy_post_hit_effects(actor, target, None);
        }
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        for (target, was_shielded, total_sp) in records {
            let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
            if self.units[energy_recipient].hp > 0 && total_sp > 0 {
                self.gain_energy(actor, energy_recipient, total_sp);
            }
            if self.units[target].hp > 0
                && let Some(mechanics) = self.mechanics(target)
            {
                mechanics.after_enemy_attack(self, target);
            }
            for owner in self.allies() {
                if self.units[owner].hp > 0
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
                }
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
    }

    pub(in crate::battle) fn resolve_official_enemy_sting_horn(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        hit_count: u8,
        total_multiplier_bp: u32,
        total_sp_hit_milli: u32,
    ) {
        let was_shielded = self.shield_amount(target) > 0;
        if let Some(rules) = self.mechanics(target) {
            rules.on_enemy_targeted(self, target);
        }
        self.notify_active_ability(actor);
        self.begin_attack();
        self.emit(EventKind::EnemyAttack, Some(actor), Some(target));
        self.enemy_action = Some(actor);
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.before_enemy_attack_seen(self, owner, target);
            }
        }
        let hits = u32::from(hit_count.max(1));
        let per_hit_mult = total_multiplier_bp / hits;
        let per_hit_sp = total_sp_hit_milli / hits;
        let mut total_sp = 0_u32;
        for step in 0..hit_count.max(1) {
            if self.units[target].hp == 0 {
                break;
            }
            self.strike(
                actor,
                target,
                DamageKind::Direct,
                Hit {
                    element,
                    multiplier_bp: per_hit_mult,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            total_sp = total_sp.saturating_add(per_hit_sp);
            if step == 0 && self.units[target].hp > 0 {
                // Monster_SW_Minion01_02_Skill01_Phase02 TriggerModifierCustomEvent(4, 6):
                // adds 1 extra Entanglement stack on top of the normal attack stack.
                self.stack_entanglement(target);
            }
        }
        self.on_ally_attacked_by_enemy(target);
        self.apply_enemy_post_hit_effects(actor, target, None);
        self.finish_enemy_action();
        self.on_enemy_attack_completed(actor);
        let energy_recipient = self.memosprite_owner(target).unwrap_or(target);
        if self.units[energy_recipient].hp > 0 && total_sp > 0 {
            self.gain_energy(actor, energy_recipient, total_sp);
        }
        if self.units[target].hp > 0
            && let Some(mechanics) = self.mechanics(target)
        {
            mechanics.after_enemy_attack(self, target);
        }
        for owner in self.allies() {
            if self.units[owner].hp > 0
                && let Some(mechanics) = self.mechanics(owner)
            {
                mechanics.after_enemy_attack_seen(self, owner, actor, target, was_shielded);
            }
        }
        self.resolve_follow_ups();
        self.notify_enemies_enemy_attacked();
    }
}
