//! Official enemy weakness-broken passive handlers (part B).

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::gauge_for;
use crate::fixture::Element;

use super::BreakState;

impl Battle<'_> {
    pub(super) fn on_enemy_weakness_broken_passive_b1(
        &mut self,
        actor: usize,
        target: usize,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        let _ = (actor, &mut *bs);
        if let EnemyPassiveKind::AsDoomsdayPart {
            has_safeguard: true,
            broken_vuln_bp,
            broken_delay_bp,
            ..
        } = passive
        {
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                if !state.as_doomsday_broken_vuln_active {
                    state.as_doomsday_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
            }
            if self.units[target].hp > 0 && broken_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
                self.shift_gauge(actor, target, delayed, false);
            }
        }
        if let EnemyPassiveKind::AsStarcrusherBoss {
            broken_vuln_bp,
            broken_delay_bp,
            break_vuln_stacks,
            break_vuln_per_stack_bp,
            break_vuln_max_stacks,
            break_vuln_turns,
            ..
        } = passive
            && self.units[target].enemy_state.toughness_layers_remaining <= 1
        {
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                state.as_starcrusher_charged = false;
                state.toughness_locked = false;
                if !state.as_starcrusher_broken_vuln_active {
                    state.as_starcrusher_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
            }
            if self.units[target].hp > 0 && broken_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
                self.shift_gauge(actor, target, delayed, false);
            }
            self.as_grant_break_party_reward(target);
            // 虫海吞噬: on Break, deals Quantum DMG, applies Vuln, and breaks all other enemies.
            let mates: Vec<_> = self
                .enemies()
                .filter(|&unit| unit != target && self.is_targetable(unit))
                .collect();
            for mate in mates {
                if self.units[mate].hp == 0 {
                    continue;
                }
                self.apply_swarm_vulnerability(
                    target,
                    mate,
                    break_vuln_stacks,
                    break_vuln_per_stack_bp,
                    break_vuln_max_stacks,
                    break_vuln_turns,
                );
                let cur_t = self.units[mate].toughness;
                if cur_t > 0 && !self.units[mate].enemy_state.toughness_locked {
                    self.set_toughness(actor, mate, 0);
                    self.resolve_weakness_break(
                        actor,
                        mate,
                        Element::Quantum,
                        None,
                        self.plan.units[actor].stats,
                    );
                }
            }
        }
    }

    pub(super) fn on_enemy_weakness_broken_passive_b2(
        &mut self,
        actor: usize,
        target: usize,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        let _ = (actor, &mut *bs);
        if let EnemyPassiveKind::AsCocoliaBoss {
            broken_vuln_bp,
            broken_delay_bp,
            ..
        } = passive
        {
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                state.as_cocolia_charged = false;
                if !state.as_cocolia_broken_vuln_active {
                    state.as_cocolia_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
            }
            if self.units[target].hp > 0 && broken_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(broken_delay_bp.min(u32::from(u16::MAX)) as u16));
                self.shift_gauge(actor, target, delayed, false);
            }
            self.as_grant_break_party_reward(target);
        }
        if matches!(passive, EnemyPassiveKind::AsCocoliaGepard { .. })
            && self.units[target]
                .enemy_state
                .as_cocolia_gepard_guard_active
        {
            self.units[target]
                .enemy_state
                .as_cocolia_gepard_guard_active = false;
            self.as_cocolia_unlock_boss_toughness(target);
        }
        if matches!(passive, EnemyPassiveKind::AsCocoliaIceEdge { .. }) {
            self.as_cocolia_clear_edge_lock(target);
        }
        match passive {
            EnemyPassiveKind::AsKafkaDominator { .. } => {
                self.as_kafka_on_steadfast_broken(actor, target);
            }
            EnemyPassiveKind::AsImmortalDeer { .. }
                if self.units[target].enemy_state.toughness_layers_remaining <= 1 =>
            {
                self.as_immortal_on_steadfast_broken(actor, target);
            }
            EnemyPassiveKind::AsHoolayAlpha { .. } => {
                self.as_hoolay_on_steadfast_broken(actor, target);
            }
            _ => {
                self.as_kafka_on_summon_broken(actor, target);
            }
        }
    }

    pub(super) fn on_enemy_weakness_broken_passive_b3(
        &mut self,
        actor: usize,
        target: usize,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        let _ = (actor, &mut *bs);
        if let EnemyPassiveKind::SundayChoir {
            p3_break_delay_bp,
            echo_break_delay_bp,
            shield_ratio_bp,
            ..
        } = passive
        {
            self.grant_sunday_team_shield(target, shield_ratio_bp);
            let extra_delay_bp = if self.units[target].enemy_state.boss_phase >= 3 {
                p3_break_delay_bp
            } else {
                echo_break_delay_bp
            };
            if self.units[target].hp > 0 && extra_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(extra_delay_bp));
                self.shift_gauge(actor, target, delayed, false);
            }
        }
        if let EnemyPassiveKind::SundayEchoSharedHp { break_delay_bp } = passive
            && self.units[target].hp > 0
            && break_delay_bp > 0
        {
            let delayed = self.units[target]
                .gauge_quanta
                .saturating_add(gauge_for(break_delay_bp));
            self.shift_gauge(actor, target, delayed, false);
        }
        if matches!(passive, EnemyPassiveKind::AquilaBoss { .. })
            && self.units[target].enemy_state.boss_phase == 2
        {
            let total_thunder = self.units[target]
                .enemy_state
                .aquila_thunder_dark
                .saturating_add(self.units[target].enemy_state.aquila_thunder_light);
            if total_thunder > 0 || self.units[target].enemy_state.aquila_ionized {
                {
                    let state = &mut self.units[target].enemy_state;
                    state.aquila_thunder_dark = 0;
                    state.aquila_thunder_light = 0;
                    state.aquila_ionized = false;
                    state.enhanced_state = false;
                    state.ai_flag = 1;
                }
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(target),
                );
                if total_thunder > 0 && self.units[target].hp > 0 {
                    self.aquila_deal_thunder_self_damage(actor, target, total_thunder);
                }
            }
        }
        if let EnemyPassiveKind::AquilaSunThunderCrow {
            temp_shift,
            thunder_shift,
        } = passive
            && let Some(owner) = self.units[target].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            if self.units[owner].enemy_state.boss_phase <= 1 {
                self.units[owner].enemy_state.aquila_temperature = self.units[owner]
                    .enemy_state
                    .aquila_temperature
                    .saturating_sub(temp_shift);
            } else if self.units[owner].enemy_state.boss_phase == 2 {
                self.units[owner].enemy_state.aquila_thunder_dark = self.units[owner]
                    .enemy_state
                    .aquila_thunder_dark
                    .saturating_sub(thunder_shift);
            }
        }
        if let EnemyPassiveKind::AntiCreatorCore {
            break_hate_reduce_bp,
            ..
        } = passive
            && self.units[target].hp > 0
            && break_hate_reduce_bp > 0
        {
            self.anti_creator_reduce_hate(target, break_hate_reduce_bp);
        }
    }

    pub(super) fn on_enemy_weakness_broken_passive_b4(
        &mut self,
        actor: usize,
        target: usize,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        let _ = (actor, &mut *bs);
        if let EnemyPassiveKind::AsFeixiaoShadowGeneral {
            broken_vuln_bp,
            break_delay_bp,
            break_heal_bp,
            ..
        } = passive
        {
            self.as_feixiao_on_boss_broken(
                actor,
                target,
                broken_vuln_bp,
                break_delay_bp,
                break_heal_bp,
            );
        }
        if let EnemyPassiveKind::AsFeixiaoPart { .. } = passive {
            self.as_feixiao_on_part_broken(actor, target);
        }
        if let EnemyPassiveKind::AsInstigatorPhantylia {
            broken_vuln_bp,
            break_delay_bp,
            break_heal_bp,
            ..
        } = passive
        {
            self.as_instigator_on_boss_broken(
                actor,
                target,
                broken_vuln_bp,
                break_delay_bp,
                break_heal_bp,
            );
        }
        if let EnemyPassiveKind::AsInstigatorAbundanceLotus { .. } = passive {
            self.units[target].enemy_state.damage_reduction_bp = 0;
        }
        if let EnemyPassiveKind::AsInstigatorDestructionLotus {
            break_delay_bp,
            broken_vuln_bp,
            ..
        } = passive
        {
            let state = &mut self.units[target].enemy_state;
            state.damage_reduction_bp = 0;
            if !state.as_instigator_lotus_broken_vuln_active {
                state.as_instigator_lotus_broken_vuln_active = true;
                state.incoming_vulnerability_bp = state
                    .incoming_vulnerability_bp
                    .saturating_add(broken_vuln_bp);
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(actor),
                    Some(target),
                );
            }
            if self.units[target].hp > 0 && break_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(u16::try_from(break_delay_bp).unwrap_or(5_000)));
                self.shift_gauge(actor, target, delayed, false);
            }
        }
    }
}
