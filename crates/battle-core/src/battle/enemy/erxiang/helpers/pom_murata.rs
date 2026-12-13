//! Pom-Pom King and Murata Painter boss helpers.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::SummonTurn;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::GAUGE_FULL;

impl Battle<'_> {
    pub(in crate::battle) fn init_pom_pom_king_wave(&mut self, _boss: usize) {
        self.enemy_pom_pom_king_countdown = Some(SummonTurn {
            name: "pom_pom_king_order",
            speed_micros: 100_000_000,
            gauge_quanta: GAUGE_FULL,
            can_advance: false,
            advanced_to_front: false,
        });
    }

    pub(in crate::battle) fn resolve_pom_pom_king_order_turn(&mut self) {
        let Some(boss) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "5014020"))
        else {
            self.enemy_pom_pom_king_countdown = None;
            return;
        };
        if let Some(countdown) = &mut self.enemy_pom_pom_king_countdown {
            countdown.gauge_quanta = GAUGE_FULL;
            countdown.advanced_to_front = false;
        }
        // Summon enemy-side 「合金保姆」 (5012120) if a dormant slot is available.
        self.summon_specific_enemy(boss, "5012120", None);
        // Summon/activate party-side 「合金保姆」 (max 1, untargetable).
        self.units[boss].enemy_state.pom_pom_king_ally_nanny_active = true;
    }

    pub(in crate::battle) fn pom_pom_king_on_punchline_gained(
        &mut self,
        source: Option<usize>,
        delta: u32,
    ) {
        if delta == 0 {
            return;
        }
        let bosses: Vec<usize> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.units[unit].enemy_state.pom_pom_king_ally_nanny_active
                    && self.is_official_enemy_id(unit, "5014020")
            })
            .collect();
        for boss in bosses {
            let (threshold, true_dmg_bp, exit_dmg_bp) = match &self.plan.units[boss].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::PomPomKingBoss {
                        nanny_charge_threshold,
                        nanny_true_dmg_bp,
                        steam_exit_dmg_bp,
                        ..
                    } => (nanny_charge_threshold, nanny_true_dmg_bp, steam_exit_dmg_bp),
                    _ => continue,
                },
                _ => continue,
            };
            if threshold == 0 {
                continue;
            }
            self.units[boss].enemy_state.pom_pom_king_ally_nanny_charge = self.units[boss]
                .enemy_state
                .pom_pom_king_ally_nanny_charge
                .saturating_add(delta);
            while self.units[boss].hp > 0
                && self.units[boss].enemy_state.pom_pom_king_ally_nanny_charge >= threshold
            {
                self.units[boss].enemy_state.pom_pom_king_ally_nanny_charge -= threshold;
                let attacker = source
                    .filter(|&u| self.is_party_unit(u) && self.units[u].hp > 0)
                    .or_else(|| self.allies().find(|&u| self.units[u].hp > 0))
                    .unwrap_or(0);
                // Enhanced Basic Attack from party-side 「合金保姆」: True DMG + remove 1 stack 长效抗菌.
                let dmg = percentage_of(self.effective_max_hp(boss), true_dmg_bp).max(1);
                self.deal_damage(attacker, boss, DamageKind::TrueDamage, dmg, false);
                if self.units[boss].hp > 0
                    && self.units[boss]
                        .enemy_state
                        .pom_pom_king_antibacterial_stacks
                        > 0
                {
                    self.units[boss]
                        .enemy_state
                        .pom_pom_king_antibacterial_stacks -= 1;
                    if self.units[boss]
                        .enemy_state
                        .pom_pom_king_antibacterial_stacks
                        == 0
                        && self.units[boss].enemy_state.pom_pom_king_steam_active
                    {
                        let state = &mut self.units[boss].enemy_state;
                        state.pom_pom_king_steam_active = false;
                        state.enhanced_state = false;
                        state.enhanced_damage_bonus_bp = 0;
                        state.damage_reduction_bp = 0;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                            Some(attacker),
                            Some(boss),
                        );
                        let exit_dmg =
                            percentage_of(self.effective_max_hp(boss), exit_dmg_bp).max(1);
                        self.deal_damage(attacker, boss, DamageKind::TrueDamage, exit_dmg, false);
                    }
                }
            }
        }
    }

    pub(in crate::battle) fn trigger_pom_pom_king_labor_joy(
        &mut self,
        actor: usize,
        action: Action,
        target: Option<usize>,
    ) {
        if self.units[actor].pom_pom_king_labor_joy_turns == 0 {
            return;
        }
        let is_basic = matches!(action, Action::Basic);
        let is_skill = matches!(action, Action::Skill | Action::EnhancedSkill);
        if !is_basic && !is_skill {
            return;
        }
        let boss_params = self.enemies().find_map(|unit| {
            if self.units[unit].hp == 0 {
                return None;
            }
            match &self.plan.units[unit].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::PomPomKingBoss {
                        labor_true_dmg_bp,
                        labor_punchline,
                        labor_sp,
                        ..
                    } => Some((unit, labor_true_dmg_bp, labor_punchline, labor_sp)),
                    _ => None,
                },
                _ => None,
            }
        });
        let Some((boss, true_dmg_bp, punchline, sp)) = boss_params else {
            return;
        };
        // Consume 劳动最快乐！ (triggers at most once per application).
        self.units[actor].pom_pom_king_labor_joy_turns = 0;
        if is_basic {
            let dmg_target = target
                .filter(|&u| self.enemies().contains(&u) && self.units[u].hp > 0)
                .unwrap_or(boss);
            if self.units[dmg_target].hp > 0 {
                let dmg = percentage_of(self.effective_max_hp(dmg_target), true_dmg_bp).max(1);
                self.deal_damage(actor, dmg_target, DamageKind::TrueDamage, dmg, false);
            }
            self.grant_punchline_from_enemy(actor, punchline);
        } else if is_skill {
            self.restore_skill_points(actor, sp.min(u32::from(u8::MAX)) as u8);
        }
    }

    pub(in crate::battle) fn expire_pom_pom_king_labor_joy_at_turn_end(&mut self, actor: usize) {
        if self.units[actor].pom_pom_king_labor_joy_turns > 0 {
            self.units[actor].pom_pom_king_labor_joy_turns -= 1;
        }
    }

    pub(in crate::battle) fn pom_pom_king_on_enemy_defeated(&mut self, dead_enemy: usize) {
        if self.is_official_enemy_id(dead_enemy, "5014020") {
            self.enemy_pom_pom_king_countdown = None;
            return;
        }
        if let Kit::OfficialEnemy(kit) = &self.plan.units[dead_enemy].kit
            && let EnemyPassiveKind::PomPomKingEnemyNanny { death_punchline } = kit.passive
        {
            self.grant_punchline_from_enemy(dead_enemy, death_punchline);
        }
    }

    pub(in crate::battle) fn murata_painter_apply_inferno(
        &mut self,
        caster: usize,
        target: usize,
        turns: u8,
        base_chance_bp: u32,
    ) {
        if self.units[target].hp == 0 || turns == 0 {
            return;
        }
        if self.roll_status(caster, target, base_chance_bp, false) {
            self.units[target].murata_painter_inferno_turns = turns;
            self.units[target].murata_painter_inferno_source = caster;
            self.emit(
                EventKind::StatusApplied(StatusKind::BalefireBind),
                Some(caster),
                Some(target),
            );
        }
    }

    pub(in crate::battle) fn murata_painter_on_ally_turn_start(&mut self, actor: usize) {
        if self.units[actor].murata_painter_inferno_turns == 0 || self.units[actor].hp == 0 {
            return;
        }
        let source = self.units[actor].murata_painter_inferno_source;
        let ratio_bp = self
            .plan
            .units
            .get(source)
            .and_then(|unit| match &unit.kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::MurataPainterInferno {
                        turn_start_ratio_bp,
                        ..
                    } => Some(turn_start_ratio_bp),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or(20_000);
        let caster_atk = self.effective_attack(source);
        let base_damage = percentage_of(caster_atk, ratio_bp).max(1);
        let before = self.units[actor].hp;
        let after = before.saturating_sub(base_damage);
        let dealt = before.saturating_sub(after);
        self.units[actor].hp = after;
        if dealt > 0 {
            self.emit(
                EventKind::Damage {
                    kind: DamageKind::DamageOverTime,
                    amount: dealt,
                    hp_loss: dealt,
                    absorbed: 0,
                    critical: false,
                },
                Some(source),
                Some(actor),
            );
        }
        if after == 0 {
            self.confirm_defeat(source, actor);
        }
    }

    pub(in crate::battle) fn murata_painter_on_ally_action(
        &mut self,
        actor: usize,
        attacking: bool,
    ) {
        if self.units[actor].murata_painter_inferno_turns == 0 || self.units[actor].hp == 0 {
            return;
        }
        let source = self.units[actor].murata_painter_inferno_source;
        let (fail_ratio_bp, endure_dr_bp, extinguish_chance_bp, endure_turns) = self
            .plan
            .units
            .get(source)
            .and_then(|unit| match &unit.kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::MurataPainterInferno {
                        extinguish_fail_ratio_bp,
                        endure_dr_bp,
                        extinguish_chance_bp,
                        endure_turns,
                        ..
                    } => Some((
                        extinguish_fail_ratio_bp,
                        endure_dr_bp,
                        extinguish_chance_bp,
                        endure_turns,
                    )),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or((7_000, 3_000, 3_300, 1));
        if attacking {
            // Simulates 【扑灭火焰】: chance to extinguish immediately; on failure, deals Fire DMG.
            let roll = self.rng.below(10_000) as u32;
            if roll < extinguish_chance_bp {
                self.units[actor].murata_painter_inferno_turns = 0;
                self.emit(
                    EventKind::StatusExpired(StatusKind::BalefireBind),
                    Some(source),
                    Some(actor),
                );
            } else {
                let fail_dmg = percentage_of(self.effective_attack(source), fail_ratio_bp).max(1);
                let before = self.units[actor].hp;
                let after = before.saturating_sub(fail_dmg);
                let dealt = before.saturating_sub(after);
                self.units[actor].hp = after;
                if dealt > 0 {
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount: dealt,
                            hp_loss: dealt,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(source),
                        Some(actor),
                    );
                }
                if after == 0 {
                    self.confirm_defeat(source, actor);
                }
            }
        } else {
            // Simulates 【忍耐灼烧】: defensive action gains 【忍耐】 DMG taken reduction.
            self.apply_ally_buff(
                actor,
                actor,
                crate::battle::support::AllyBuffKind::DamageReduction,
                endure_dr_bp,
                endure_turns.max(1),
            );
        }
    }

    pub(in crate::battle) fn murata_painter_on_ally_turn_end(&mut self, actor: usize) {
        if self.units[actor].murata_painter_inferno_turns == 0 {
            return;
        }
        self.units[actor].murata_painter_inferno_turns -= 1;
        if self.units[actor].murata_painter_inferno_turns == 0 {
            let source = self.units[actor].murata_painter_inferno_source;
            self.emit(
                EventKind::StatusExpired(StatusKind::BalefireBind),
                Some(source),
                Some(actor),
            );
        }
    }

    pub(in crate::battle) fn murata_painter_on_summon_defeated(
        &mut self,
        killer: usize,
        summon: usize,
    ) {
        let (owner, stacks, death_boss_hp_bp, death_sp) = {
            let state = &mut self.units[summon].enemy_state;
            let info = (
                state.summon_owner,
                state.murata_painter_enhance_stacks,
                state.murata_painter_enhance_death_boss_hp_bp,
                state.murata_painter_enhance_death_sp,
            );
            state.murata_painter_enhance_stacks = 0;
            state.max_hp_scale_bp = 10_000;
            info
        };
        if let Some(boss) = owner
            && self.units[boss].hp > 0
        {
            self.units[summon].enemy_state.dormant_summon = true;
            if stacks > 0 {
                if death_sp > 0 {
                    self.restore_skill_points(killer, death_sp);
                }
                let ratio_bp = death_boss_hp_bp.saturating_mul(u32::from(stacks));
                let boss_dmg = percentage_of(self.effective_max_hp(boss), ratio_bp).max(1);
                let before = self.units[boss].hp;
                let after = before.saturating_sub(boss_dmg);
                let dealt = before.saturating_sub(after);
                self.units[boss].hp = after;
                if dealt > 0 {
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Direct,
                            amount: dealt,
                            hp_loss: dealt,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(killer),
                        Some(boss),
                    );
                }
                if after == 0 && !self.try_boss_phase_transition(boss) {
                    self.confirm_defeat(killer, boss);
                }
            }
        }
    }
}
