//! Official enemy break-recovery lifecycle hook.

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EliteAiKind;
use crate::battle::enemy::EnemyActionSelector;
use crate::battle::enemy::EnemyPassiveKind;

impl Battle<'_> {
    pub(in crate::battle) fn on_enemy_break_recovered(&mut self, actor: usize) {
        if self.dispatch_enemy_break_recovered(actor) {
            return;
        }
        let elite_kind = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.selector {
                EnemyActionSelector::Elite(kind) => Some(kind),
                _ => None,
            },
            _ => None,
        };
        if self.on_enemy_break_recovered_part_1(actor, elite_kind) {
            return;
        }
        if self.on_enemy_break_recovered_part_2(actor, elite_kind) {
            return;
        }
        let _ = self.on_enemy_break_recovered_part_3(actor, elite_kind);
    }

    fn on_enemy_break_recovered_part_1(
        &mut self,
        actor: usize,
        elite_kind: Option<EliteAiKind>,
    ) -> bool {
        match elite_kind {
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(crate::battle::enemy::jarilo::fragmentum::Ai::GuardianShadow))) => {
let state = &mut self.units[actor].enemy_state;
                state.ai_flag = if state.ai_flag <= 3 { 1 } else { 3 };
true
}
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(crate::battle::enemy::jarilo::fragmentum::Ai::FrigidProwler))) => {
self.units[actor].enemy_state.ai_flag = 1;
true
}
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Aurumaton(crate::battle::enemy::luofu::aurumaton::Ai::AurumatonGatekeeper)))
                if self.units[actor].enemy_state.aux_flag
                    && !self.units[actor].enemy_state.enhanced_state
                    && !self.is_crowd_controlled(actor) => {
self.units[actor].enemy_state.aux_flag = false;
                self.enter_sanction_mode(actor);
true
}
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::BossesB(crate::battle::enemy::penacony::bosses_b::Ai::SamSwarm)))
                // 易伤 from exiting 基因复制 clears when recovering from Weakness Break.
                if self.units[actor].enemy_state.sam_break_vuln_active => {
self.units[actor].enemy_state.sam_break_vuln_active = false;
                self.units[actor].enemy_state.incoming_vulnerability_bp = 0;
true
}
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::BossesB(crate::battle::enemy::penacony::bosses_b::Ai::Sunday))) => {
if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::SundayChoir {
                        p12_layers,
                        p3_layers,
                        ..
                    } = kit.passive
                {
                    let layers = if self.units[actor].enemy_state.boss_phase >= 3 {
                        p3_layers
                    } else {
                        p12_layers
                    };
                    self.units[actor].enemy_state.toughness_layers_remaining = layers;
                }
true
}
            _ => false,
        }
    }

    fn on_enemy_break_recovered_part_2(
        &mut self,
        actor: usize,
        elite_kind: Option<EliteAiKind>,
    ) -> bool {
        match elite_kind {
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::Titans(
                crate::battle::enemy::amphoreus::titans::Ai::JudgeOfOblivion,
            ))) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::JudgeOfOblivionPassive {
                        stance_layers,
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.toughness_layers_remaining = stance_layers;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.judge_of_oblivion_broken_vuln_active {
                        state.judge_of_oblivion_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                let as_passive = match &self.plan.units[actor].kit {
                    Kit::OfficialEnemy(kit) => Some(kit.passive),
                    _ => None,
                };
                if let Some(EnemyPassiveKind::AsFeixiaoShadowGeneral {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                }) = as_passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_feixiao_broken_vuln_active {
                        state.as_feixiao_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                    // Restore toughness on broken parts when Boss recovers from break.
                    let parts: Vec<_> = self
                        .enemies()
                        .filter(|&u| {
                            u != actor
                                && self.units[u].hp > 0
                                && self.units[u].enemy_state.summon_owner == Some(actor)
                                && self.units[u].toughness == 0
                        })
                        .collect();
                    for part in parts {
                        let max_t = self.plan.units[part].kit.max_toughness();
                        self.set_toughness(actor, part, max_t);
                    }
                }
                if let Some(EnemyPassiveKind::AsInstigatorPhantylia {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                }) = as_passive
                {
                    let lotus_dr = self.units[actor].enemy_state.as_instigator_lotus_dr_bp;
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp.saturating_add(lotus_dr).min(9_000);
                    if state.as_instigator_broken_vuln_active {
                        state.as_instigator_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                if let Some(EnemyPassiveKind::AsInstigatorAbundanceLotus {
                    unbroken_dr_bp, ..
                }) = as_passive
                {
                    self.units[actor].enemy_state.damage_reduction_bp = unbroken_dr_bp;
                }
                if let Some(EnemyPassiveKind::AsInstigatorDestructionLotus {
                    unbroken_dr_bp,
                    broken_vuln_bp,
                    ..
                }) = as_passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_instigator_lotus_broken_vuln_active {
                        state.as_instigator_lotus_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Vulnerability),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn on_enemy_break_recovered_part_3(
        &mut self,
        actor: usize,
        elite_kind: Option<EliteAiKind>,
    ) -> bool {
        match elite_kind {
            Some(EliteAiKind::AsDoomsdayRightHand | EliteAiKind::AsDoomsdayLeftHand) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::AsDoomsdayPart {
                        has_safeguard: true,
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_doomsday_broken_vuln_active {
                        state.as_doomsday_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
                true
            }
            Some(EliteAiKind::ApocalypticShadow(
                crate::battle::enemy::apocalyptic_shadow::Ai::BossesA(
                    crate::battle::enemy::apocalyptic_shadow::bosses_a::Ai::Starcrusher,
                ),
            )) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::AsStarcrusherBoss {
                        stance_layers,
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.toughness_layers_remaining = stance_layers;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_starcrusher_broken_vuln_active {
                        state.as_starcrusher_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
                true
            }
            Some(EliteAiKind::ApocalypticShadow(
                crate::battle::enemy::apocalyptic_shadow::Ai::BossesA(
                    crate::battle::enemy::apocalyptic_shadow::bosses_a::Ai::Cocolia,
                ),
            )) => {
                if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
                    && let EnemyPassiveKind::AsCocoliaBoss {
                        unbroken_dr_bp,
                        broken_vuln_bp,
                        ..
                    } = kit.passive
                {
                    let state = &mut self.units[actor].enemy_state;
                    state.damage_reduction_bp = unbroken_dr_bp;
                    if state.as_cocolia_broken_vuln_active {
                        state.as_cocolia_broken_vuln_active = false;
                        state.incoming_vulnerability_bp = state
                            .incoming_vulnerability_bp
                            .saturating_sub(broken_vuln_bp);
                    }
                }
                true
            }
            Some(EliteAiKind::ApocalypticShadow(
                crate::battle::enemy::apocalyptic_shadow::Ai::BossesA(
                    crate::battle::enemy::apocalyptic_shadow::bosses_a::Ai::Kafka,
                ),
            )) => {
                self.as_kafka_on_recover_from_break(actor);
                true
            }
            Some(EliteAiKind::ApocalypticShadow(
                crate::battle::enemy::apocalyptic_shadow::Ai::BossesB(
                    crate::battle::enemy::apocalyptic_shadow::bosses_b::Ai::Immortal,
                ),
            )) => {
                self.as_immortal_on_recover_from_break(actor);
                true
            }
            Some(EliteAiKind::ApocalypticShadow(
                crate::battle::enemy::apocalyptic_shadow::Ai::BossesB(
                    crate::battle::enemy::apocalyptic_shadow::bosses_b::Ai::Hoolay,
                ),
            )) => {
                self.as_hoolay_on_recover_from_break(actor);
                true
            }
            _ => false,
        }
    }
}
