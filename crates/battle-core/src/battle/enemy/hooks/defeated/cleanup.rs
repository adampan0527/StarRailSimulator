//! Cleanup helpers when an official enemy is defeated.

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;

impl Battle<'_> {
    pub(super) fn cleanup_defeated_enemy_marks(
        &mut self,
        dead_enemy: usize,
        killer: usize,
    ) -> bool {
        if self.dispatch_enemy_defeated(dead_enemy, killer) {
            return true;
        }
        self.units[dead_enemy].enemy_state.supported_by.clear();
        self.units[dead_enemy].enemy_state.vanity_crown = None;
        self.units[dead_enemy].enemy_state.vanity_attack_damage = 0;
        self.units[dead_enemy].enemy_state.guarded_by = None;
        self.units[dead_enemy].enemy_state.guard_triggered_in_attack = false;
        let guarded_by_dead: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != dead_enemy
                    && !self.units[unit].enemy_state.guard_triggered_in_attack
                    && matches!(
                        self.units[unit].enemy_state.guarded_by,
                        Some((guardian, _)) if guardian == dead_enemy
                    )
            })
            .collect();
        for unit in guarded_by_dead {
            self.units[unit].enemy_state.guarded_by = None;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(dead_enemy),
                Some(unit),
            );
        }
        self.clear_supporting_fire_from(dead_enemy);
        self.clear_team_target_lock_from(dead_enemy, None);
        self.clear_taunt_from(dead_enemy);
        self.clear_scholar_preach_from(dead_enemy);
        if std::mem::replace(
            &mut self.units[dead_enemy].enemy_state.war_armor_halo_active,
            false,
        ) {
            self.refresh_war_armor_halos(false);
        }
        self.refresh_shape_shifter_draining_hit();
        self.units[dead_enemy].enemy_state.stealth = false;
        self.units[dead_enemy]
            .enemy_state
            .stealth_break_vuln_pending_clear = false;
        self.check_clear_stealth_if_all_stealthed();
        if self.is_official_enemy_id(dead_enemy, "4052020")
            && self.units[dead_enemy].enemy_state.enhanced_state
        {
            self.clear_mirage_command(dead_enemy);
        } else {
            self.check_clear_mirage_command_if_alone();
        }
        if self.is_official_enemy_id(dead_enemy, "4052020") {
            self.check_unicorn_ultra_ready_clear();
        }
        if self.units[dead_enemy].enemy_state.deadlock_target.is_some() {
            self.finish_claymore_deadlock(dead_enemy, false);
        }
        if self.units[dead_enemy].enemy_state.shadow_archer
            && let Some(owner) = self.units[dead_enemy].enemy_state.summon_owner
            && self.units[owner].hp > 0
        {
            let loss_bp = self.units[dead_enemy].enemy_state.shadow_death_hp_loss_bp;
            let loss = percentage_of(self.effective_max_hp(owner), loss_bp);
            if loss > 0 {
                let hp_before = self.units[owner].hp;
                let hp_after = hp_before.saturating_sub(loss);
                self.units[owner].hp = hp_after;
                if hp_after == 0 {
                    self.clear_defeated_effects(owner);
                    self.emit(EventKind::UnitDefeated, Some(dead_enemy), Some(owner));
                    self.on_official_enemy_defeated(owner, killer);
                }
            }
        }
        self.trigger_black_tide_revenge_on_enemy_death(dead_enemy);
        // Sun Griffin Debuff_Avatar_Status: when an ally defeats an enemy, dispel 1 Sun Mark
        // (preferring the killer, else 1 random marked ally).
        if self.is_party_unit(killer) {
            if self.units[killer].sun_mark_owner.take().is_some() {
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(killer),
                    Some(killer),
                );
            } else {
                let marked: Vec<_> = self
                    .party_units()
                    .filter(|&unit| {
                        self.units[unit].hp > 0 && self.units[unit].sun_mark_owner.is_some()
                    })
                    .collect();
                if !marked.is_empty() {
                    let chosen = marked[self.rng.below(marked.len() as u64) as usize];
                    self.units[chosen].sun_mark_owner = None;
                    self.emit(
                        EventKind::StatusExpired(StatusKind::TargetLock),
                        Some(killer),
                        Some(chosen),
                    );
                }
            }
        }
        // Clear Sun/Moon marks owned by the defeated Griffin/Unicorn (RemoveWhenCasterDead).
        let party_units: Vec<_> = self.party_units().collect();
        for unit in party_units {
            if self.units[unit].sun_mark_owner == Some(dead_enemy) {
                self.units[unit].sun_mark_owner = None;
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(dead_enemy),
                    Some(unit),
                );
            }
            if self.units[unit].moon_mark_owner == Some(dead_enemy) {
                self.units[unit].moon_mark_owner = None;
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(dead_enemy),
                    Some(unit),
                );
            }
        }
        false
    }

    pub(super) fn cleanup_defeated_enemy_summons(&mut self, dead_enemy: usize, killer: usize) {
        let _ = killer;
        if self.enemy_manta_countdown.is_some() {
            let any_living_wave_berth = self.enemies().any(|enemy| {
                self.units[enemy].hp > 0
                    && matches!(
                        &self.plan.units[enemy].kit,
                        Kit::OfficialEnemy(kit)
                            if matches!(
                                kit.passive,
                                EnemyPassiveKind::LadyOfCrashingWaves { .. }
                                    | EnemyPassiveKind::WaveBerthAndDeathrattleAll { .. }
                                    | EnemyPassiveKind::WaveBerthAndDeathrattleAdjacent { .. }
                            )
                    )
            });
            if !any_living_wave_berth {
                self.end_manta_passive_up_countdown();
            }
        }
        // Yanqing Flying Sword defeat: when all swords are defeated, unlock Yanqing's weaknesses,
        // remove +50 SPD, and deal 10% Max HP (floor 1 HP) to Yanqing (Monster_W2_Yanqing_00_Skill02_Insert_Over).
        if let Some(owner) = self.units[dead_enemy].enemy_state.summon_owner
            && self.units[owner].hp > 0
            && self.units[owner].enemy_state.yanqing_sword_formation_active
            && matches!(
                &self.plan.units[dead_enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::YanqingFlyingSword
            )
        {
            let any_sword_alive = self.enemies().any(|unit| {
                unit != dead_enemy
                    && self.units[unit].hp > 0
                    && self.units[unit].enemy_state.summon_owner == Some(owner)
                    && matches!(
                        &self.plan.units[unit].kit,
                        Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::YanqingFlyingSword
                    )
            });
            if !any_sword_alive {
                let break_hp_loss_bp = match &self.plan.units[owner].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::YanqingSwordFormation {
                            break_hp_loss_bp, ..
                        } => break_hp_loss_bp,
                        _ => 1_000,
                    },
                    _ => 1_000,
                };
                let state = &mut self.units[owner].enemy_state;
                state.yanqing_sword_formation_active = false;
                state.toughness_locked = false;
                state.speed_bonus_micros = 0;
                let max_hp = self.effective_max_hp(owner);
                let raw_loss = percentage_of(max_hp, break_hp_loss_bp);
                let max_allowed = self.units[owner].hp.saturating_sub(1);
                let loss = raw_loss.min(max_allowed);
                if loss > 0 {
                    self.units[owner].hp -= loss;
                    self.enemy_hp_lost = self.enemy_hp_lost.saturating_add(loss);
                    self.emit(
                        EventKind::Damage {
                            kind: DamageKind::Additional,
                            amount: loss,
                            hp_loss: loss,
                            absorbed: 0,
                            critical: false,
                        },
                        Some(owner),
                        Some(owner),
                    );
                }
            }
        }
        self.cleanup_defeated_boss_summons(dead_enemy);
    }

    fn cleanup_defeated_boss_summons(&mut self, dead_enemy: usize) {
        // Argenti final defeat: ForceKill all living statues without triggering deathrattles.
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::ArgentiBoss
        ) {
            let statues: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != dead_enemy
                        && self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other)
                                if matches!(
                                    other.enemy_id.as_str(),
                                    "3021020" | "3021030" | "3021040"
                                )
                        )
                })
                .collect();
            for statue in statues {
                self.units[statue].enemy_state.deathrattle_triggered = true;
                self.confirm_defeat(dead_enemy, statue);
            }
        }
        self.sparkle_con_on_enemy_defeated(dead_enemy);
        self.pom_pom_king_on_enemy_defeated(dead_enemy);
        // Aventurine final defeat: dismiss any active dice and clear NoGambling debuffs.
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::AventurineBoss { .. })
        ) {
            self.cleanup_aventurine_gamble_artifacts(dead_enemy);
        }
        // Hoolay final defeat: ForceKill all living Borisin wolves (MMonster_W2_LycanKing_00_RageListener OnBeforeDying).
        if matches!(
            &self.plan.units[dead_enemy].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::HoolayWarhead { .. })
        ) {
            let wolves: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    unit != dead_enemy
                        && self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(other)
                                if other.enemy_id == "2032010" || other.enemy_id == "2032020"
                        )
                })
                .collect();
            for wolf in wolves {
                self.confirm_defeat(dead_enemy, wolf);
            }
        }
        let any_living_moon_rage = self.enemies().any(|enemy| {
            self.units[enemy].hp > 0
                && matches!(
                    &self.plan.units[enemy].kit,
                    Kit::OfficialEnemy(kit)
                        if matches!(
                            kit.passive,
                            EnemyPassiveKind::MoonRage { .. }
                                | EnemyPassiveKind::HoolayWarhead { .. }
                        )
                )
        });
        if !any_living_moon_rage {
            self.enemy_bloodlust_stacks = 0;
            self.enemy_moon_rage_active = false;
            self.enemy_moon_rage_countdown = None;
        }
    }

    pub(super) fn sweep_vanity_only_enemies(&mut self, _killer: usize) {
        // 3012040 本真沉沦 (SelfDestory_Controller): whenever any enemy dies and 0 living
        // non-3012040 enemies remain, any living 3012040 immediately self-destructs.
        let any_living_non_vanity = self.enemies().any(|unit| {
            self.units[unit].hp > 0
                && !matches!(
                    &self.plan.units[unit].kit,
                    Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::VanitySelfDestruct
                )
        });
        if !any_living_non_vanity {
            let living_vanities: Vec<_> = self
                .enemies()
                .filter(|&unit| {
                    self.units[unit].hp > 0
                        && matches!(
                            &self.plan.units[unit].kit,
                            Kit::OfficialEnemy(kit)
                                if kit.passive == EnemyPassiveKind::VanitySelfDestruct
                        )
                })
                .collect();
            for ghost in living_vanities {
                if self.units[ghost].hp > 0 {
                    self.confirm_defeat(ghost, ghost);
                }
            }
        }
    }
}
