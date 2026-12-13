//! Official enemy weakness-broken passive handlers (part A).

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::enemy::EnemyBuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::resolve::gauge_for;
use crate::battle::support::percentage_of;

use super::BreakState;

impl Battle<'_> {
    pub(super) fn on_enemy_weakness_broken_passive_a1(
        &mut self,
        actor: usize,
        target: usize,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        let _ = (actor, &mut *bs);

        let mut transferred_pp: Option<(u8, u32)> = None;
        let state = &mut self.units[target].enemy_state;
        match passive {
            EnemyPassiveKind::Safeguard {
                extra_break_delay_bp: delay_bp,
                broken_vulnerability_bp,
                ..
            } => {
                if state.damage_reduction_bp > 0 {
                    bs.had_enhanced = true;
                }
                state.damage_reduction_bp = 0;
                state.incoming_vulnerability_bp = broken_vulnerability_bp;
                bs.applied_safeguard_vuln = broken_vulnerability_bp > 0;
                bs.extra_break_delay_bp = bs.extra_break_delay_bp.saturating_add(delay_bp);
            }
            EnemyPassiveKind::MoonRage { .. } if state.moon_rage => {
                state.moon_rage = false;
                state.speed_ratio_bonus_bp = 0;
                bs.had_enhanced = true;
            }
            EnemyPassiveKind::HoolayWarhead { .. } => {
                state.ai_flag = 1;
                if state.moon_rage {
                    state.moon_rage = false;
                    state.speed_ratio_bonus_bp = 0;
                    state.hoolay_bloodlust = 0;
                    bs.had_enhanced = true;
                }
            }
            EnemyPassiveKind::StarcrusherCarapace {
                break_vuln_stacks,
                break_vuln_per_stack_bp,
                break_vuln_max_stacks,
                break_vuln_turns,
                ..
            } if state.enhanced_state => {
                state.enhanced_state = false;
                state.damage_reduction_bp = 0;
                if state.aux_flag && state.ai_flag == 3 {
                    // Breaking during Phase 2 孕灾虫甲 cancels 坍星之卵 charge.
                    state.ai_flag = 4;
                }
                state.aux_flag = false;
                bs.had_enhanced = true;
                let boss_max_toughness = self.plan.units[target].kit.max_toughness();
                bs.starcrusher_break_splash = Some((
                    boss_max_toughness,
                    break_vuln_stacks,
                    break_vuln_per_stack_bp,
                    break_vuln_max_stacks,
                    break_vuln_turns,
                ));
            }
            EnemyPassiveKind::PerformancePoint { .. }
                if state.performance_points > 0 && !state.performance_point_transferred =>
            {
                let stacks = state.performance_points;
                let per_stack_bp = state.performance_point_damage_bp;
                state.performance_points = 0;
                state.performance_point_damage_bp = 0;
                state.performance_point_transferred = true;
                bs.had_enhanced = true;
                transferred_pp = Some((stacks, per_stack_bp));
            }
            _ => {}
        }

        if matches!(passive, EnemyPassiveKind::SamSecondaryCombustion { .. })
            && self.units[target].enemy_state.enhanced_state
        {
            self.exit_sam_secondary_combustion(target, actor, false);
        }

        if let Some((stacks, per_stack_bp)) = transferred_pp {
            let recipient = self.memosprite_owner(actor).unwrap_or(actor);
            self.grant_ally_performance_points(target, recipient, stacks, per_stack_bp);
        }
        if matches!(passive, EnemyPassiveKind::W5EaterRumination)
            && self.units[target].enemy_state.eater_devour.is_some()
        {
            let recipient = self.memosprite_owner(actor).unwrap_or(actor);
            let reward = self.allies().contains(&recipient).then_some(recipient);
            self.release_eater_devour(target, reward);
        }
        if matches!(passive, EnemyPassiveKind::W5SnakemanBreakCleanse) {
            self.clear_beast_venom_from(target, true);
        }
        if matches!(passive, EnemyPassiveKind::SvarogRobotArm) {
            self.release_svarog_capture(target, true);
        }
        {
            let state = &mut self.units[target].enemy_state;
            let before = state.dispellable_buffs.len();
            state
                .dispellable_buffs
                .retain(|b| !matches!(b, EnemyBuffKind::ZandarPermanentFastAction));
            if state.dispellable_buffs.len() < before {
                state.zandar_in_fast_action_turn = false;
            }
        }
    }

    pub(super) fn on_enemy_weakness_broken_passive_a2(
        &mut self,
        actor: usize,
        target: usize,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        let _ = (actor, &mut *bs);
        if let EnemyPassiveKind::JudgeOfOblivionPassive {
            break_delay_bp,
            broken_vuln_bp,
            break_self_dmg_bp,
            ..
        } = passive
            && self.units[target].enemy_state.toughness_layers_remaining <= 1
        {
            let had_charge02 = self.units[target]
                .enemy_state
                .judge_of_oblivion_charge02_active;
            {
                let state = &mut self.units[target].enemy_state;
                state.damage_reduction_bp = 0;
                if !state.judge_of_oblivion_broken_vuln_active {
                    state.judge_of_oblivion_broken_vuln_active = true;
                    state.incoming_vulnerability_bp = state
                        .incoming_vulnerability_bp
                        .saturating_add(broken_vuln_bp);
                }
                if had_charge02 {
                    state.judge_of_oblivion_charge02_active = false;
                    state.judge_of_oblivion_charge02_target = None;
                    if state.boss_phase >= 2 && state.ai_flag == 4 {
                        state.ai_flag = 5;
                    }
                }
            }
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(target),
            );
            if had_charge02 {
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(target),
                    Some(target),
                );
            }
            if self.units[target].hp > 0 && break_delay_bp > 0 {
                let delayed = self.units[target]
                    .gauge_quanta
                    .saturating_add(gauge_for(break_delay_bp));
                self.shift_gauge(actor, target, delayed, false);
            }
            if self.units[target].hp > 0 && break_self_dmg_bp > 0 {
                let self_dmg = percentage_of(self.effective_max_hp(target), break_self_dmg_bp);
                if self_dmg > 0 {
                    let before = self.units[target].hp;
                    let after = before.saturating_sub(self_dmg);
                    let loss = before - after;
                    self.units[target].hp = after;
                    self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Additional,
                            amount: loss,
                            hp_loss: loss,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(target),
                        Some(target),
                    );
                    if after == 0 && !self.try_boss_phase_transition(target) {
                        self.confirm_defeat(actor, target);
                    }
                }
            }
        }
    }
}
