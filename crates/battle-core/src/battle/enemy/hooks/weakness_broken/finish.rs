//! Post-break splash, status expiry, and cleanup helpers.

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EliteAiKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;

use super::BreakState;

impl Battle<'_> {
    pub(super) fn finish_weakness_broken_splashes(
        &mut self,
        actor: usize,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        let _ = (actor, &mut *bs);
        if let Some((
            boss_max_toughness,
            vuln_stacks,
            vuln_per_stack_bp,
            vuln_max_stacks,
            vuln_turns,
        )) = bs.starcrusher_break_splash
        {
            let teammates: Vec<_> = self
                .enemies()
                .filter(|&unit| unit != target && self.units[unit].hp > 0)
                .collect();
            for mate in teammates {
                if self.units[mate].hp == 0 {
                    continue;
                }
                let current_toughness = self.units[mate].toughness;
                if current_toughness > 0 && !self.units[mate].enemy_state.toughness_locked {
                    let next_toughness = current_toughness.saturating_sub(boss_max_toughness);
                    self.set_toughness(actor, mate, next_toughness);
                    if next_toughness == 0 {
                        self.on_enemy_weakness_broken(actor, mate);
                    }
                }
                if self.units[mate].hp > 0 {
                    self.apply_swarm_vulnerability(
                        target,
                        mate,
                        vuln_stacks,
                        vuln_per_stack_bp,
                        vuln_max_stacks,
                        vuln_turns,
                    );
                }
            }
        }

        if let Some((remaining_pigments, color_break_max_hp_bp)) = bs.peacock_break_hits {
            let per_slot_loss = percentage_of(self.effective_max_hp(target), color_break_max_hp_bp);
            for _ in 0..remaining_pigments {
                if self.units[target].hp == 0 {
                    break;
                }
                let loss = self.units[target].hp.min(per_slot_loss);
                if loss > 0 {
                    self.units[target].hp -= loss;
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
                }
            }
        }

        if matches!(passive, EnemyPassiveKind::SupportingFire { .. }) {
            self.clear_supporting_fire_from(target);
        }

        if matches!(
            elite_kind,
            Some(EliteAiKind::Jarilo(
                crate::battle::enemy::jarilo::Ai::Fragmentum(
                    crate::battle::enemy::jarilo::fragmentum::Ai::GuardianShadow
                )
            ))
        ) {
            self.clear_edicts_from(target);
        }
        if matches!(
            elite_kind,
            Some(EliteAiKind::Luofu(
                crate::battle::enemy::luofu::Ai::Borisin(
                    crate::battle::enemy::luofu::borisin::Ai::HowlingCasket
                )
            ))
        ) || matches!(
            passive,
            EnemyPassiveKind::MoonRage { .. } | EnemyPassiveKind::HoolayWarhead { .. }
        ) {
            self.refresh_moon_rage_countdown();
        }
        if matches!(passive, EnemyPassiveKind::YanqingFlyingSword) && self.units[target].hp > 0 {
            self.confirm_defeat(actor, target);
        }
    }

    pub(super) fn finish_weakness_broken_statuses(
        &mut self,
        actor: usize,
        target: usize,
        bs: BreakState,
    ) {
        let _ = actor;
        if bs.had_enhanced {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(target),
            );
        }
        if bs.applied_safeguard_vuln {
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(actor),
                Some(target),
            );
        }
        if let Some(locked_unit) = bs.locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(actor),
                Some(locked_unit),
            );
        }
        for locked_unit in bs.multi_locked {
            self.emit(
                EventKind::StatusExpired(StatusKind::TargetLock),
                Some(actor),
                Some(locked_unit),
            );
        }
        if bs.had_counter {
            self.emit(
                EventKind::StatusExpired(StatusKind::CounterStance),
                Some(actor),
                Some(target),
            );
        }
        if bs.extra_break_delay_bp > 0 {
            self.delay_action(actor, target, bs.extra_break_delay_bp);
        }
        self.abort_black_tide_revenge_if_triggered(target);
        if self.is_official_enemy_id(target, "4052020")
            && self.units[target].enemy_state.enhanced_state
        {
            self.clear_mirage_command(target);
        }
        if self.is_official_enemy_id(target, "4033020")
            && self.units[target].enemy_state.deadlock_target.is_some()
        {
            self.finish_claymore_deadlock(target, true);
        }
        if self.is_official_enemy_id(target, "4053020")
            && self.units[target].enemy_state.enhanced_state
            && let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
            && let EnemyPassiveKind::HurricaneMother {
                weak_hp_ratio_bp,
                weak_def_down_bp,
                weak_delay_bp,
                self_hp_loss_bp,
                ..
            } = kit.passive
        {
            let remaining = self.units[target].enemy_state.unicorn_summon_count;
            self.unicorn_summon_weakened(
                target,
                remaining,
                weak_hp_ratio_bp,
                weak_def_down_bp,
                weak_delay_bp,
                self_hp_loss_bp,
            );
        }
    }
}
