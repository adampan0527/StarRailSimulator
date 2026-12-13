//! Flame Reaver, Zandar, and Judge of Oblivion helpers.

use crate::Action;
use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::SummonTurn;
use crate::battle::enemy::EnemyBuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::support::percentage_of;
use crate::fixture::Element;

use crate::battle::enemy::EnemySkillAction;
use crate::battle::resolve::MOON_RAGE_COUNTDOWN_SPEED_MICROS;

impl Battle<'_> {
    pub(in crate::battle) fn flame_reaver_summon_vessels(
        &mut self,
        boss: usize,
        count: u8,
        skill_tag: u8,
        hp_cost_bp: u32,
    ) {
        let max_hp = self.effective_max_hp(boss);
        let cost_per_vessel = percentage_of(max_hp, hp_cost_bp);
        for _ in 0..count {
            let living_enemies = self
                .enemies()
                .filter(|&unit| self.units[unit].hp > 0)
                .count();
            if living_enemies >= 5 {
                break;
            }
            let owner_prefix = format!("{}:summon:", self.plan.units[boss].id);
            let slot = self.enemies().find(|&unit| {
                unit != boss
                    && self.units[unit].hp == 0
                    && self.units[unit].enemy_state.dormant_summon
                    && self.plan.units[unit].id.starts_with(&owner_prefix)
                    && self.is_official_enemy_id(unit, "4032020")
            });
            let Some(slot) = slot else {
                break;
            };
            self.activate_dormant_summon(boss, slot, false, None);
            let actual_cost = cost_per_vessel.min(self.units[boss].hp.saturating_sub(1));
            self.units[boss].hp -= actual_cost;
            self.units[boss].enemy_state.flame_reaver_agony_pool = self.units[boss]
                .enemy_state
                .flame_reaver_agony_pool
                .saturating_add(actual_cost);
            let v_state = &mut self.units[slot].enemy_state;
            v_state.flame_reaver_vessel_skill = skill_tag;
            v_state.flame_reaver_vessel_hp_cost = actual_cost;
            v_state.flame_reaver_co_sacrifice = false;
            v_state.action_suspended = true;
        }
    }

    pub(in crate::battle) fn flame_reaver_absorb_vessels(
        &mut self,
        boss: usize,
        grant_calamity: bool,
    ) {
        let max_calamity = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::FlameReaverBoss { max_calamity, .. } => max_calamity,
                _ => 16,
            },
            _ => 16,
        };
        let vessels: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4032020")
                    && self.units[unit].enemy_state.summon_owner == Some(boss)
            })
            .collect();
        let mut total_heal = 0_u32;
        let mut absorbed = 0_u8;
        for vessel in vessels {
            let cost =
                std::mem::take(&mut self.units[vessel].enemy_state.flame_reaver_vessel_hp_cost);
            total_heal = total_heal.saturating_add(cost);
            absorbed = absorbed.saturating_add(1);
            self.units[vessel].enemy_state.summon_owner = None;
            self.units[vessel].enemy_state.flame_reaver_co_sacrifice = false;
            self.units[vessel].hp = 0;
            self.units[vessel].departed = true;
            self.units[vessel].enemy_state.dormant_summon = true;
        }
        let heal = total_heal.min(self.units[boss].enemy_state.flame_reaver_agony_pool);
        self.units[boss].enemy_state.flame_reaver_agony_pool = self.units[boss]
            .enemy_state
            .flame_reaver_agony_pool
            .saturating_sub(heal);
        if heal > 0 && self.units[boss].hp > 0 {
            self.restore_hp_unmodified(boss, boss, heal);
        }
        if grant_calamity && absorbed > 0 {
            let stacks = &mut self.units[boss].enemy_state.flame_reaver_calamity_stacks;
            *stacks = stacks.saturating_add(absorbed).min(max_calamity);
        }
    }

    pub(in crate::battle) fn flame_reaver_on_vessel_defeated(
        &mut self,
        actor: usize,
        vessel: usize,
        boss: usize,
    ) {
        let lost_cost =
            std::mem::take(&mut self.units[vessel].enemy_state.flame_reaver_vessel_hp_cost);
        self.units[vessel].enemy_state.dormant_summon = true;
        self.units[vessel].enemy_state.summon_owner = None;
        self.units[boss].enemy_state.flame_reaver_agony_pool = self.units[boss]
            .enemy_state
            .flame_reaver_agony_pool
            .saturating_sub(lost_cost);

        let (dr_per_stack_bp, hp_cost_bp) = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::FlameReaverBoss {
                    dr_per_stack_bp,
                    hp_cost_bp,
                    ..
                } => (dr_per_stack_bp, hp_cost_bp),
                _ => (1_000, 500),
            },
            _ => (1_000, 500),
        };
        let (p1_dmg_bp, p2_dmg_bp) = match &self.plan.units[vessel].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::FlameReaverVessel {
                    p1_death_dmg_bp,
                    p2_death_dmg_bp,
                } => (p1_death_dmg_bp, p2_death_dmg_bp),
                _ => (600, 200),
            },
            _ => (600, 200),
        };
        // 403401010 永别的决绝: lose 1 stack of DR per defeated vessel.
        {
            let state = &mut self.units[boss].enemy_state;
            state.flame_reaver_dr_stacks = state.flame_reaver_dr_stacks.saturating_sub(1);
            state.damage_reduction_bp =
                dr_per_stack_bp.saturating_mul(u32::from(state.flame_reaver_dr_stacks));
        }
        // 403401008 / 403202003 / 403202004: Physical HP backlash to Flame Reaver.
        let phase = self.units[boss].enemy_state.boss_phase;
        let backlash_bp = if phase >= 2 { p2_dmg_bp } else { p1_dmg_bp };
        let backlash = percentage_of(self.effective_max_hp(boss), backlash_bp).max(1);
        if self.units[boss].hp > 0 {
            self.deal_damage(actor, boss, DamageKind::Additional, backlash, false);
        }
        // 403401009 迷失的共祭 (Phase 2): if 灾难之力 > 0, consume 1 stack & HP% to immediately re-summon vessel.
        if self.units[boss].hp > 0
            && self.units[boss].enemy_state.boss_phase >= 2
            && self.units[boss].enemy_state.flame_reaver_calamity_stacks > 0
        {
            self.units[boss].enemy_state.flame_reaver_calamity_stacks -= 1;
            self.flame_reaver_summon_vessels(boss, 1, 2, hp_cost_bp);
        }
    }

    pub(in crate::battle) fn init_zandar_wave(&mut self, zandar: usize) {
        let gen_sum: u32 = self.units.iter().map(|u| u.memosprite_generation).sum();
        self.units[zandar]
            .enemy_state
            .zandar_observed_memosprite_gen = gen_sum;
        self.units[zandar].enemy_state.zandar_phase2 = false;
        self.units[zandar].enemy_state.zandar_phase1_spawn_count = 0;
        self.units[zandar].enemy_state.zandar_phase2_defeat_count = 0;
        self.units[zandar].enemy_state.zandar_skill16_count = 1;
        self.enemy_zandar_countdown = Some(SummonTurn::new(
            "神话生命演化系统",
            MOON_RAGE_COUNTDOWN_SPEED_MICROS,
        ));
    }

    pub(in crate::battle) fn resolve_zandar_event_turn(&mut self) {
        let Some(zandar) = self
            .enemies()
            .find(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4044010"))
        else {
            self.enemy_zandar_countdown = None;
            return;
        };
        if !self.units[zandar].enemy_state.zandar_phase2 {
            // Form 1 (演化形态): 【神话生命演化系统】 summons up to 2x 4012010 (泰坦眷属).
            self.enemy_zandar_countdown = Some(SummonTurn::new(
                "神话生命演化系统",
                MOON_RAGE_COUNTDOWN_SPEED_MICROS,
            ));
            let mut spawned = 0_u8;
            for _ in 0..2 {
                let before = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                self.summon_specific_enemy(zandar, "4012010", None);
                let after = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                if after > before {
                    spawned = spawned.saturating_add(1);
                }
            }
            if spawned > 0 {
                self.notify_zandar_phase1_spawn(spawned);
            }
        } else {
            // Form 2 (论证形态): 【CALL _毁灭论证法】 empowers next Skill16.
            self.units[zandar].enemy_state.zandar_skill16_count = self.units[zandar]
                .enemy_state
                .zandar_skill16_count
                .saturating_add(1);
            self.enemy_zandar_countdown = Some(SummonTurn::new(
                "CALL _毁灭论证法",
                MOON_RAGE_COUNTDOWN_SPEED_MICROS,
            ));
        }
    }

    pub(in crate::battle) fn sync_zandar_memosprite_summons(&mut self) {
        let gen_sum: u32 = self.units.iter().map(|u| u.memosprite_generation).sum();
        let zandars: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].hp > 0 && self.is_official_enemy_id(unit, "4044010"))
            .collect();
        for zandar in zandars {
            let observed = self.units[zandar]
                .enemy_state
                .zandar_observed_memosprite_gen;
            if gen_sum > observed {
                let delta = u8::try_from(gen_sum - observed).unwrap_or(u8::MAX);
                self.units[zandar]
                    .enemy_state
                    .zandar_observed_memosprite_gen = gen_sum;
                if !self.units[zandar].enemy_state.zandar_phase2 {
                    self.notify_zandar_phase1_spawn(delta);
                }
            }
        }
    }

    pub(in crate::battle) fn notify_zandar_phase1_spawn(&mut self, count: u8) {
        if count == 0 {
            return;
        }
        let zandars: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4044010")
                    && !self.units[unit].enemy_state.zandar_phase2
            })
            .collect();
        for zandar in zandars {
            let threshold = match &self.plan.units[zandar].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::ZandarEntelechy {
                        phase1_spawn_threshold,
                        ..
                    } => phase1_spawn_threshold,
                    _ => continue,
                },
                _ => continue,
            };
            let next = self.units[zandar]
                .enemy_state
                .zandar_phase1_spawn_count
                .saturating_add(count);
            self.units[zandar].enemy_state.zandar_phase1_spawn_count = next;
            if next >= threshold {
                self.zandar_switch_to_phase2(zandar);
            }
        }
    }

    pub(in crate::battle) fn notify_zandar_phase2_defeat(&mut self, count: u8) {
        if count == 0 {
            return;
        }
        let zandars: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                self.units[unit].hp > 0
                    && self.is_official_enemy_id(unit, "4044010")
                    && self.units[unit].enemy_state.zandar_phase2
            })
            .collect();
        for zandar in zandars {
            let (threshold, skill16_action) = match &self.plan.units[zandar].kit {
                Kit::OfficialEnemy(kit) => {
                    let threshold = match kit.passive {
                        EnemyPassiveKind::ZandarEntelechy {
                            phase2_defeat_threshold,
                            ..
                        } => phase2_defeat_threshold,
                        _ => continue,
                    };
                    let action = kit.skills.get(9).map(|s| s.action);
                    (threshold, action)
                }
                _ => continue,
            };
            let next = self.units[zandar]
                .enemy_state
                .zandar_phase2_defeat_count
                .saturating_add(count);
            self.units[zandar].enemy_state.zandar_phase2_defeat_count = next;
            if next >= threshold {
                if let Some(EnemySkillAction::Amphoreus(
                    crate::battle::enemy::amphoreus::Skill::BlackTideBosses(
                        crate::battle::enemy::amphoreus::black_tide_bosses::Skill::ZandarFirstCause {
                            element,
                            base_total_multiplier_bp,
                            per_stack_bonus_bp,
                            sp_hit_milli,
                            entangle_chance_bp,
                            entangle_delay_bp,
                            entangle_dmg_bp,
                            entangle_turns,
                        },
                    ),
                )) = skill16_action
                {
                    self.zandar_cast_first_cause(
                        zandar,
                        element,
                        base_total_multiplier_bp,
                        per_stack_bonus_bp,
                        sp_hit_milli,
                        entangle_chance_bp,
                        entangle_delay_bp,
                        entangle_dmg_bp,
                        entangle_turns,
                    );
                }
            } else {
                // Refill Black Tide creature while in Form 2 and below threshold.
                let (primary_id, fallback_id) = if next % 2 == 1 {
                    ("4032010", "4032030")
                } else {
                    ("4032030", "4032010")
                };
                let before = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                self.summon_specific_enemy(zandar, primary_id, None);
                let after = self.enemies().filter(|&u| self.units[u].hp > 0).count();
                if after == before {
                    self.summon_specific_enemy(zandar, fallback_id, None);
                }
            }
        }
    }

    pub(in crate::battle) fn zandar_apply_form_switch_vuln(&mut self, zandar: usize) {
        let (vuln_bp, max_stacks) = match &self.plan.units[zandar].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::ZandarEntelechy {
                    form_switch_vuln_bp,
                    form_switch_max_stacks,
                    ..
                } => (form_switch_vuln_bp, form_switch_max_stacks),
                _ => return,
            },
            _ => return,
        };
        let state = &mut self.units[zandar].enemy_state;
        if state.zandar_form_switch_stacks < max_stacks {
            state.zandar_form_switch_stacks += 1;
            state.incoming_vulnerability_bp =
                state.incoming_vulnerability_bp.saturating_add(vuln_bp);
            self.emit(
                EventKind::StatusApplied(StatusKind::Vulnerability),
                Some(zandar),
                Some(zandar),
            );
        }
    }

    pub(in crate::battle) fn zandar_clear_law_buffs_from(&mut self, zandar: usize) {
        let affected: Vec<_> = self
            .enemies()
            .filter(|&unit| self.units[unit].enemy_state.zandar_law_source == Some(zandar))
            .collect();
        for unit in affected {
            let state = &mut self.units[unit].enemy_state;
            state
                .dispellable_buffs
                .retain(|b| !matches!(b, EnemyBuffKind::ZandarPermanentFastAction));
            state.zandar_in_fast_action_turn = false;
            state.zandar_law_punishment_bp = 0;
            state.zandar_law_source = None;
        }
    }

    pub(in crate::battle) fn zandar_switch_to_phase2(&mut self, zandar: usize) {
        if self.units[zandar].hp == 0 || self.units[zandar].enemy_state.zandar_phase2 {
            return;
        }
        {
            let state = &mut self.units[zandar].enemy_state;
            state.zandar_phase2 = true;
            state.ai_flag = 1;
            state.zandar_phase1_spawn_count = 0;
            state.zandar_phase2_defeat_count = 0;
            state.zandar_skill16_count = 1;
        }
        self.zandar_apply_form_switch_vuln(zandar);
        for summon_id in ["4032010", "4032030", "4032010", "4032030"] {
            self.summon_specific_enemy(zandar, summon_id, None);
        }
        self.enemy_zandar_countdown = Some(SummonTurn::new(
            "CALL _毁灭论证法",
            MOON_RAGE_COUNTDOWN_SPEED_MICROS,
        ));
    }

    #[allow(clippy::too_many_arguments)]
    pub(in crate::battle) fn zandar_cast_first_cause(
        &mut self,
        zandar: usize,
        element: Element,
        base_total_multiplier_bp: u32,
        per_stack_bonus_bp: u32,
        sp_hit_milli: u32,
        entangle_chance_bp: u32,
        entangle_delay_bp: u16,
        entangle_dmg_bp: u32,
        _entangle_turns: u32,
    ) {
        if self.units[zandar].hp == 0 {
            return;
        }
        let stacks = self.units[zandar].enemy_state.zandar_skill16_count.max(1);
        let extra_stacks = u32::from(stacks.saturating_sub(1));
        let bonus_bp = percentage_of(base_total_multiplier_bp, per_stack_bonus_bp)
            .saturating_mul(extra_stacks);
        let total_mult_bp = base_total_multiplier_bp.saturating_add(bonus_bp);
        let living_party: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        if !living_party.is_empty() {
            let split_mult_bp = total_mult_bp / living_party.len() as u32;
            let targets: Vec<_> = living_party
                .iter()
                .map(|&unit| (unit, split_mult_bp, sp_hit_milli))
                .collect();
            let primary = living_party[0];
            self.resolve_official_enemy_multi_hit(zandar, primary, &targets, element, None);
            let mut pool: Vec<_> = living_party
                .into_iter()
                .filter(|&unit| self.units[unit].hp > 0)
                .collect();
            let entangle_dmg_u16 = u16::try_from(entangle_dmg_bp).unwrap_or(u16::MAX);
            for _ in 0..usize::from(stacks) {
                if pool.is_empty() {
                    break;
                }
                let idx = self.rng.below(pool.len() as u64) as usize;
                let victim = pool.swap_remove(idx);
                if self.roll_effect(zandar, victim, entangle_chance_bp) {
                    self.apply_enemy_entanglement(
                        zandar,
                        victim,
                        entangle_delay_bp,
                        entangle_dmg_u16,
                    );
                }
            }
        }
        // Switch back to Form 1 (演化形态).
        self.zandar_clear_law_buffs_from(zandar);
        let gen_sum: u32 = self.units.iter().map(|u| u.memosprite_generation).sum();
        {
            let state = &mut self.units[zandar].enemy_state;
            state.zandar_phase2 = false;
            state.ai_flag = 1;
            state.zandar_phase1_spawn_count = 0;
            state.zandar_phase2_defeat_count = 0;
            state.zandar_skill16_count = 1;
            state.zandar_observed_memosprite_gen = gen_sum;
        }
        self.zandar_apply_form_switch_vuln(zandar);
        self.enemy_zandar_countdown = Some(SummonTurn::new(
            "神话生命演化系统",
            MOON_RAGE_COUNTDOWN_SPEED_MICROS,
        ));
    }

    pub(in crate::battle) fn zandar_cleanse_ally_control(&mut self, actor: usize, target: usize) {
        let had_frozen = self.units[target].frozen.take().is_some();
        let had_entangle = self.units[target].entanglement.take().is_some();
        let before_debuffs = self.units[target].debuffs.len();
        self.units[target]
            .debuffs
            .retain(|status| !status.kind.is_control());
        let had_ctrl_debuff = self.units[target].debuffs.len() < before_debuffs;
        self.units[target].outrage_target = None;
        if had_frozen {
            self.emit(
                EventKind::StatusExpired(StatusKind::Frozen),
                Some(actor),
                Some(target),
            );
        }
        if had_entangle {
            self.emit(
                EventKind::StatusExpired(StatusKind::Entangled),
                Some(actor),
                Some(target),
            );
        }
        if had_frozen || had_entangle || had_ctrl_debuff {
            self.emit(EventKind::StatusCleared, Some(actor), Some(target));
        }
    }

    pub(in crate::battle) fn trigger_zandar_antinomy_on_ultimate(&mut self, actor: usize) {
        if self.units[actor].zandar_antinomy_turns == 0 {
            return;
        }
        let hp_loss_bp = self.units[actor].zandar_antinomy_hp_loss_bp;
        self.units[actor].zandar_antinomy_turns = 0;
        self.units[actor].zandar_antinomy_hp_loss_bp = 0;
        self.units[actor].zandar_antinomy_saved_energy_milli = 0;
        if hp_loss_bp == 0 || self.units[actor].hp == 0 {
            return;
        }
        let total_loss = percentage_of(self.effective_max_hp(actor), hp_loss_bp);
        if total_loss == 0 {
            return;
        }
        let shield = self.shield_amount(actor);
        let shield_absorbed = total_loss.min(shield);
        if shield_absorbed > 0 {
            self.deplete_shields(actor, shield_absorbed);
        }
        let remaining = total_loss.saturating_sub(shield_absorbed);
        let before = self.units[actor].hp;
        if remaining > 0 && before > 1 {
            let actual = remaining.min(before - 1);
            self.units[actor].hp = before - actual;
            self.emit(
                EventKind::HpSpent { amount: actual },
                Some(actor),
                Some(actor),
            );
        }
    }

    pub(in crate::battle) fn expire_zandar_antinomy_at_turn_end(&mut self, actor: usize) {
        if self.units[actor].zandar_antinomy_turns == 0 {
            return;
        }
        self.units[actor].zandar_antinomy_turns -= 1;
        if self.units[actor].zandar_antinomy_turns == 0 {
            let saved = self.units[actor].zandar_antinomy_saved_energy_milli;
            self.units[actor].zandar_antinomy_saved_energy_milli = 0;
            self.units[actor].zandar_antinomy_hp_loss_bp = 0;
            let cap = self.plan.units[actor].kit.max_energy_milli();
            if cap > 0 {
                self.set_energy(actor, actor, saved.min(cap));
            }
        }
    }

    pub(in crate::battle) fn judge_of_oblivion_reduce_toughness_floor_one(
        &mut self,
        boss: usize,
        reduction: u16,
    ) {
        if self.units[boss].hp == 0
            || self.units[boss].enemy_state.toughness_locked
            || reduction == 0
        {
            return;
        }
        let cur = self.units[boss].toughness;
        if cur <= 1 {
            return;
        }
        let after = cur.saturating_sub(reduction).max(1);
        self.set_toughness(boss, boss, after);
    }

    pub(in crate::battle) fn judge_of_oblivion_reduce_toughness_on_summon_death(
        &mut self,
        attacker: usize,
        boss: usize,
    ) {
        let reduction = match &self.plan.units[boss].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::JudgeOfOblivionPassive {
                    execution_death_toughness,
                    ..
                } => execution_death_toughness,
                _ => return,
            },
            _ => return,
        };
        if self.units[boss].hp == 0
            || self.units[boss].enemy_state.toughness_locked
            || self.units[boss].toughness == 0
            || reduction == 0
        {
            return;
        }
        let mut remaining = reduction;
        while remaining > 0
            && self.units[boss].hp > 0
            && !self.units[boss].enemy_state.toughness_locked
            && self.units[boss].toughness > 0
        {
            let cur = self.units[boss].toughness;
            let used = remaining.min(cur);
            let after = cur - used;
            remaining -= used;
            self.set_toughness(attacker, boss, after);
            if after == 0 {
                let source_stats = self.plan.units[attacker].stats;
                self.resolve_weakness_break(
                    attacker,
                    boss,
                    Element::Imaginary,
                    Some(Action::Basic),
                    source_stats,
                );
                let layers = self.units[boss]
                    .enemy_state
                    .toughness_layers_remaining
                    .saturating_sub(1);
                self.units[boss].enemy_state.toughness_layers_remaining = layers;
                if layers > 0 && self.units[boss].hp > 0 {
                    let layer_max = self.units[boss].enemy_state.layer_max_toughness;
                    if layer_max > 0 {
                        self.set_toughness(attacker, boss, layer_max);
                    }
                } else {
                    break;
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Batch 29: 5014010 火花大会@Official (SparkleCon) & 5014020 合金机铠•帕姆王 (PomPomKing)
    // -------------------------------------------------------------------------
}
