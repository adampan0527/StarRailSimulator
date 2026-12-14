//! Damage application, shield absorption, HP loss reactions, and lethal checks.

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;

impl Battle<'_> {
    pub(in crate::battle) fn deal_damage(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        amount: u32,
        critical: bool,
    ) {
        let Some((target, amount, absorbed, remaining_after_team, shield_absorbed, incoming)) =
            self.deal_damage_absorb_shields(actor, target, kind, amount, critical)
        else {
            return;
        };
        let hp_loss = self.deal_damage_apply_hp_loss(actor, target, kind, amount, incoming);
        if target < self.plan.ally_count && (amount > 0 || hp_loss > 0) {
            self.equipment_on_ally_hit_or_hp_loss(target);
        }
        self.deal_damage_post_hit_a(
            actor,
            target,
            kind,
            amount,
            hp_loss,
            absorbed,
            remaining_after_team,
            shield_absorbed,
            critical,
        );
        self.deal_damage_post_hit_b(actor, target, kind, amount, hp_loss, critical);
        if self.units[target].hp == 0 {
            if let Some(mechanics) = self.mechanics(target)
                && mechanics.prevent_defeat(self, target)
                && self.units[target].hp > 0
            {
                return;
            }
            if self.enemies().contains(&actor)
                && self.allies().contains(&target)
                && (self.try_team_rescue(actor, target)
                    || (matches!(kind, DamageKind::Direct | DamageKind::FollowUp)
                        && self.try_ally_rescue(target)))
            {
                return;
            }
            if self.allies().contains(&target) && self.aquila_try_black_erosion(target) {
                return;
            }
            if self.enemies().contains(&target)
                && (self.aquila_try_disable_part(actor, target)
                    || self.try_anti_creator_part_break(actor, target)
                    || self.try_official_enemy_revive(target)
                    || self.try_boss_phase_transition(target))
            {
                return;
            }
            self.confirm_defeat(actor, target);
        }
    }

    fn deal_damage_absorb_shields(
        &mut self,
        actor: usize,
        mut target: usize,
        kind: DamageKind,
        amount: u32,
        critical: bool,
    ) -> Option<(usize, u32, u32, u32, u32, u32)> {
        if matches!(
            &self.plan.units[target].kit,
            Kit::OfficialEnemy(kit)
                if matches!(
                    kit.passive,
                    EnemyPassiveKind::SundayEchoSharedHp { .. }
                        | EnemyPassiveKind::PolluxArmSharedHp { .. }
                        | EnemyPassiveKind::AsFeixiaoPart { .. }
                        | EnemyPassiveKind::AsPenacony(
                            crate::battle::enemy::apocalyptic_shadow::penacony::Passive::BanacademicStaff { .. }
                                | crate::battle::enemy::apocalyptic_shadow::penacony::Passive::SundayEcho { .. },
                        )
                        | EnemyPassiveKind::AsAmphoreus(
                            crate::battle::enemy::apocalyptic_shadow::amphoreus::Passive::PolluxArm { .. },
                        )
                )
        ) && let Some(owner) = self.units[target].enemy_state.summon_owner
            && owner != target
            && self.units[owner].hp > 0
        {
            target = owner;
        }
        if !matches!(kind, DamageKind::DamageOverTime)
            && let Some((guardian, _)) = self.units[target].enemy_state.guarded_by
            && guardian != target
            && self.units[guardian].hp > 0
        {
            self.units[target].enemy_state.guard_triggered_in_attack = true;
            target = guardian;
        }
        if self.units[target].enemy_state.barrier_active
            && !matches!(kind, DamageKind::DamageOverTime)
        {
            self.units[target].enemy_state.barrier_active = false;
            self.emit(
                EventKind::Damage {
                    kind,
                    amount: 0,
                    hp_loss: 0,
                    absorbed: amount,
                    critical,
                },
                Some(actor),
                Some(target),
            );
            self.emit(
                EventKind::StatusExpired(StatusKind::Barrier),
                Some(actor),
                Some(target),
            );
            return None;
        }
        let team_shield_absorbed = if self.is_party_unit(target) && self.sunday_team_shield > 0 {
            let blocked = self.sunday_team_shield.min(amount);
            self.sunday_team_shield -= blocked;
            if self.sunday_team_shield == 0 {
                self.emit(EventKind::ShieldDepleted, Some(actor), Some(target));
            }
            blocked
        } else {
            0
        };
        let remaining_after_team = amount - team_shield_absorbed;
        let shield_absorbed = {
            let state = &self.units[target];
            let fixture = state.magnitude(StatusKind::Shield);
            let unit_shield = state
                .shields
                .iter()
                .map(|shield| shield.amount)
                .fold(fixture, u32::max);
            unit_shield.min(remaining_after_team)
        };
        let mut absorbed = team_shield_absorbed + shield_absorbed;
        let mut incoming = amount - absorbed;
        if incoming > 0 && self.is_party_unit(target) {
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(rules) = self.mechanics(owner)
                {
                    let blocked = rules
                        .absorb_ally_damage(self, owner, incoming)
                        .min(incoming);
                    incoming -= blocked;
                    absorbed += blocked;
                }
            }
        }
        Some((
            target,
            amount,
            absorbed,
            remaining_after_team,
            shield_absorbed,
            incoming,
        ))
    }

    fn deal_damage_apply_hp_loss(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        amount: u32,
        incoming: u32,
    ) -> u32 {
        let preserved_hp = u32::from(self.protect_from_fatal_hp_overflow(target, incoming));
        let tomb_max_pips = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::DeathTomb { max_pips, .. } => Some(max_pips),
                _ => None,
            },
            _ => None,
        };
        let hp_loss = if let Some(max_pips) = tomb_max_pips {
            // 3012030 永眠墓碣 (301203003 化入永恒的延续): fixed 5 HP pips; loses 1 pip per attack,
            // Weakness Break, or DoT tick regardless of raw damage numbers.
            let should_deduct = match kind {
                DamageKind::DamageOverTime | DamageKind::WeaknessBreak => amount > 0,
                _ => {
                    if amount > 0
                        && self.units[target].enemy_state.death_tomb_attack_index_hit
                            != self.attack_index
                    {
                        self.units[target].enemy_state.death_tomb_attack_index_hit =
                            self.attack_index;
                        true
                    } else {
                        false
                    }
                }
            };
            if should_deduct && self.units[target].enemy_state.death_tomb_pips > 0 {
                self.units[target].enemy_state.death_tomb_pips -= 1;
            }
            let remaining_pips = self.units[target].enemy_state.death_tomb_pips;
            let max_hp = self.effective_max_hp(target).max(1);
            let target_hp = if remaining_pips == 0 {
                0
            } else {
                let scaled = u64::from(max_hp).saturating_mul(u64::from(remaining_pips))
                    / u64::from(max_pips.max(1));
                u32::try_from(scaled).unwrap_or(max_hp).max(1)
            };
            let before = self.units[target].hp;
            let loss = before.saturating_sub(target_hp);
            self.units[target].hp = target_hp;
            loss
        } else {
            let state = &mut self.units[target];
            let loss = state.hp.saturating_sub(preserved_hp).min(incoming);
            state.hp -= loss;
            loss
        };
        if matches!(
            self.plan.units[target].kit,
            Kit::Enemy(_) | Kit::OfficialEnemy(_)
        ) {
            self.enemy_hp_lost += hp_loss;
        }
        if hp_loss > 0
            && matches!(
                &self.plan.units[target].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(
                        kit.passive,
                        EnemyPassiveKind::AquilaPart { .. }
                            | EnemyPassiveKind::AquilaSunThunderCrow { .. }
                            | EnemyPassiveKind::AsDoomsdayPart { .. }
                    )
            )
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && owner != target
            && self.units[owner].hp > 0
        {
            let mirrored = hp_loss.min(self.units[owner].hp);
            self.units[owner].hp -= mirrored;
            self.enemy_hp_lost += mirrored;
            if self.units[owner].hp == 0 && !self.try_boss_phase_transition(owner) {
                self.confirm_defeat(actor, owner);
            }
        }
        if hp_loss > 0
            && self.is_party_unit(actor)
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && owner != target
            && self.units[owner].hp > 0
            && self.is_official_enemy_id(owner, "2004014")
        {
            let mirrored = hp_loss.min(self.units[owner].hp);
            self.units[owner].hp -= mirrored;
            self.enemy_hp_lost += mirrored;
            if self.units[owner].hp == 0 && !self.try_boss_phase_transition(owner) {
                self.confirm_defeat(actor, owner);
            }
        }
        if amount > 0
            && self.is_party_unit(actor)
            && self.enemies().contains(&target)
            && self.units[target].enemy_state.aquila_last_hit_attack_index != self.attack_index
        {
            self.units[target].enemy_state.aquila_last_hit_attack_index = self.attack_index;
            self.aquila_on_enemy_hit_by_ally(actor);
            self.sparkle_con_on_enemy_hit_by_ally(target);
            self.as_immortal_on_enemy_hit_by_ally(target);
            self.as_hoolay_on_enemy_hit_by_ally(actor, target);
        }
        hp_loss
    }

    #[allow(clippy::too_many_arguments)]
    fn deal_damage_post_hit_a(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        amount: u32,
        hp_loss: u32,
        absorbed: u32,
        remaining_after_team: u32,
        shield_absorbed: u32,
        critical: bool,
    ) {
        self.emit(
            EventKind::Damage {
                kind,
                amount,
                hp_loss,
                absorbed,
                critical,
            },
            Some(actor),
            Some(target),
        );
        self.record_aha_damage(actor, target, kind, amount);
        self.notify_ally_damage(actor, target, kind, hp_loss);
        if self.is_party_unit(target) && hp_loss > 0 {
            self.on_pollux_ally_hp_loss(hp_loss);
        }
        self.accrue_elation_debt(actor, target, hp_loss);
        if shield_absorbed > 0 {
            self.deplete_shields(target, remaining_after_team);
            if self.enemies().contains(&target)
                && self.shield_amount(target) == 0
                && self.units[target].enemy_state.enhanced_state
                && self.units[target].enemy_state.toughness_locked
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::SundayChoir { .. })
                )
            {
                let state = &mut self.units[target].enemy_state;
                state.enhanced_state = false;
                state.toughness_locked = false;
                state.enhanced_damage_bonus_bp = 0;
                state.damage_reduction_bp = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(target),
                );
            }
        }
        let attack_index = (self.enemy_action == Some(actor)
            && matches!(kind, DamageKind::Direct | DamageKind::FollowUp))
        .then_some(self.attack_index);
        self.record_team_hp_loss(target, hp_loss, attack_index);
        // 302402006 SGE-熔火垓心: ally attacks that spent burning SP deal +30% extra fixed Fire damage.
        if amount > 0
            && matches!(kind, DamageKind::Direct)
            && self.attack_sp_spent > 0
            && self.is_party_unit(actor)
            && self.enemies().contains(&target)
            && self.units[target].hp > 0
        {
            let bonus_bp = self.active_sam_burning_sp_bonus_fire_bp();
            if bonus_bp > 0 {
                let extra = percentage_of(amount, bonus_bp);
                if extra > 0 {
                    self.deal_damage(actor, target, DamageKind::Additional, extra, false);
                }
            }
        }
        if amount > 0 {
            self.notify_ally_health_event(target, attack_index);
            if self.enemy_action == Some(actor)
                && self.enemies().contains(&actor)
                && self.units[actor].enemy_state.gold_blood_dot_ratio_bp > 0
                && self.is_party_unit(target)
            {
                self.units[target].gold_blood_attack_damage = self.units[target]
                    .gold_blood_attack_damage
                    .saturating_add(amount);
            }
            if self.enemies().contains(&target)
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::LimaoReporterPhoto { .. })
                )
            {
                let killer_candidate = if kind != DamageKind::TrueDamage {
                    let candidate = self.memosprite_owner(actor).unwrap_or(actor);
                    (self.allies().contains(&candidate) && self.units[candidate].hp > 0)
                        .then_some(candidate)
                } else {
                    None
                };
                let state = &mut self.units[target].enemy_state;
                state.limao_attack_damage = state.limao_attack_damage.saturating_add(amount);
                if let Some(candidate) = killer_candidate {
                    state.limao_killer = Some(candidate);
                }
            }
            if self.enemies().contains(&target)
                && let Some(duelist) = self.units[target].enemy_state.deadlock_target
            {
                let actual_actor = self.memosprite_owner(actor).unwrap_or(actor);
                if actual_actor == duelist {
                    let rem = self.units[target]
                        .enemy_state
                        .deadlock_hp_remaining
                        .saturating_sub(amount);
                    self.units[target].enemy_state.deadlock_hp_remaining = rem;
                    if rem == 0 && self.units[target].hp > 0 {
                        self.finish_claymore_deadlock(target, true);
                    }
                }
            }
        }
        if kind == DamageKind::Elation
            && self.enemies().contains(&target)
            && matches!(
                &self.plan.units[target].kit,
                Kit::OfficialEnemy(kit)
                    if matches!(kit.passive, EnemyPassiveKind::MagicalTroupeWeather { .. })
            )
        {
            // OnBeforeMortallyWonded (hp == 0): switches Rain -> Sun (+2 Punchline) before Deathrattle;
            // OnAfterBeingHitAll (hp > 0): switches Rain -> Sun (+2 Punchline, 25% self delay).
            self.switch_magical_troupe_to_sun(target, self.units[target].hp > 0);
        }
    }

    fn deal_damage_post_hit_b(
        &mut self,
        actor: usize,
        target: usize,
        kind: DamageKind,
        amount: u32,
        hp_loss: u32,
        critical: bool,
    ) {
        if self.enemies().contains(&actor)
            && self.is_party_unit(target)
            && matches!(kind, DamageKind::Direct | DamageKind::FollowUp)
        {
            self.enemy_attacked_party_in_action = true;
        }
        if hp_loss > 0
            && let Some(mechanics) = self.mechanics(target)
        {
            mechanics.after_hp_loss(self, target, actor, hp_loss);
        }
        if hp_loss > 0 {
            if self.enemies().contains(&target)
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            EnemyPassiveKind::AntiCreatorPartMythos { .. }
                                | EnemyPassiveKind::AntiCreatorPartLogos { .. }
                        )
                )
                && let Some(owner) = self.units[target].enemy_state.summon_owner
                && owner != target
                && self.units[owner].hp > 0
            {
                self.anti_creator_transfer_part_damage(actor, owner, kind, amount, critical);
            }
            if self.enemies().contains(&target)
                && !matches!(kind, DamageKind::DamageOverTime)
                && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                && let EnemyPassiveKind::SamSwarmBoss {
                    erosion_ratio_bp, ..
                } = kit.passive
            {
                let max_hp = self.effective_max_hp(target);
                let missing_hp = max_hp.saturating_sub(self.units[target].hp);
                let add = percentage_of(hp_loss, erosion_ratio_bp);
                let state = &mut self.units[target].enemy_state;
                state.sam_erosion_pool = state.sam_erosion_pool.saturating_add(add).min(missing_hp);
            }
            if self.units[target].enemy_state.vanity_crown.is_some()
                && !matches!(
                    kind,
                    DamageKind::DamageOverTime | DamageKind::WeaknessBreak | DamageKind::SuperBreak
                )
            {
                self.units[target].enemy_state.vanity_attack_damage = self.units[target]
                    .enemy_state
                    .vanity_attack_damage
                    .saturating_add(hp_loss);
            }
            self.notify_ally_hp_loss(target);
            if self.units[target].hp > 0
                && !self.units[target].enemy_state.aux_flag
                && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                && let EnemyPassiveKind::GuardianShadowEdicts {
                    hp_threshold_bp, ..
                } = kit.passive
            {
                let max_hp = self.effective_max_hp(target).max(1);
                if u64::from(self.units[target].hp) * 10_000
                    <= u64::from(max_hp) * u64::from(hp_threshold_bp)
                {
                    self.units[target].enemy_state.aux_flag = true;
                }
            }
            if kind == DamageKind::Elation
                && self.units[target].hp > 0
                && self.units[target].enemy_state.enhanced_state
                && matches!(
                    &self.plan.units[target].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(kit.passive, EnemyPassiveKind::CurseOfKnowledge { .. })
                )
            {
                let state = &mut self.units[target].enemy_state;
                state.enhanced_state = false;
                state.enhanced_damage_bonus_bp = 0;
                state.damage_reduction_bp = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(target),
                );
            }
            if self.units[target].hp > 0
                && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                && let EnemyPassiveKind::ApoliFallenBlood {
                    phase1_hit_advance_bp,
                    barrier_hp_threshold_bp,
                    barrier_dr_bp,
                    barrier_speed_bp,
                    barrier_break_dmg_bp,
                    ..
                } = kit.passive
            {
                self.apoli_on_damaged(
                    actor,
                    target,
                    kind,
                    hp_loss,
                    phase1_hit_advance_bp,
                    barrier_hp_threshold_bp,
                    barrier_dr_bp,
                    barrier_speed_bp,
                    barrier_break_dmg_bp,
                );
            }
        }
    }
}
