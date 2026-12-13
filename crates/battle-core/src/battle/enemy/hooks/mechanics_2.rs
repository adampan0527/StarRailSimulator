//! Official enemy turn lifecycle and shared mechanic helpers (batch 2).

use crate::DamageKind;
use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::combat_status::DebuffKind;
use crate::battle::enemy::EliteAiKind;
use crate::battle::enemy::EnemyActionSelector;
use crate::battle::enemy::EnemyBuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::enemy::OfficialEnemyKit;
use crate::battle::resolve::DamageScale;
use crate::battle::resolve::Hit;
use crate::battle::support::percentage_of;
use crate::fixture::Element;
use crate::fixture::GAUGE_FULL;

impl Battle<'_> {
    pub(in crate::battle) fn on_official_enemy_turn_end(&mut self, actor: usize) {
        if self.units[actor].enemy_state.svarog_arm_summon_cd > 0 {
            self.units[actor].enemy_state.svarog_arm_summon_cd -= 1;
        }
        // Reset Kafka Pursuit follow-up trigger budget at the end of Kafka's turn.
        if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit {
            match kit.passive {
                EnemyPassiveKind::KafkaPursuit {
                    max_triggers_per_turn,
                    ..
                } => {
                    self.units[actor].enemy_state.kafka_pursuit_charges = max_triggers_per_turn;
                }
                EnemyPassiveKind::AsKafkaDominator { .. } => {
                    self.units[actor].enemy_state.kafka_pursuit_charges = 1;
                }
                EnemyPassiveKind::AsHoolayAlpha { .. } => {
                    self.as_hoolay_on_turn_end(actor);
                }
                _ => {}
            }
        }
        let is_peacock = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::PalettePeacock { .. })
        );
        if is_peacock
            && self.units[actor].hp > 0
            && self.units[actor].toughness > 0
            && self.units[actor].enemy_state.peacock_colorful
            && self.units[actor].enemy_state.peacock_pigments.is_empty()
        {
            // MMonster_W5_Peacock_00_SkillP01_Colorful: OnPhase2 -> if CurrentColorSlotIndex == 0, exit Colorful -> Colorless.
            let state = &mut self.units[actor].enemy_state;
            state.peacock_colorful = false;
            state.min_toughness_one = true;
            state.extra_action_enabled = false;
            state.dynamic_weaknesses = [false; Element::COUNT];
            state.dynamic_res_delta_bp = [0; Element::COUNT];
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        let is_civilian_mech = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit)
                if matches!(kit.passive, EnemyPassiveKind::CivilianMechFoeMalfunction { .. })
        );
        if is_civilian_mech
            && self.units[actor].hp > 0
            && self.units[actor].enemy_state.enhanced_state
            && (self.units[actor].toughness == 0 || self.is_crowd_controlled(actor))
        {
            // Monster_W3_Clock_03_Initiate_02: OnActionEnd removes Charge if CC'd/Broken.
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.aux_flag = false;
            state.aux_counter = 0;
            state.ai_flag = 1;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        if let Some(delay_ratio_bp) = self.units[actor]
            .enemy_state
            .next_turn_delay_ratio_bp
            .take()
            && self.units[actor].hp > 0
        {
            let gauge = u64::try_from(u128::from(GAUGE_FULL) * u128::from(delay_ratio_bp) / 10_000)
                .unwrap_or(GAUGE_FULL);
            self.units[actor].gauge_quanta = gauge;
        }
    }

    pub(in crate::battle) fn on_enemy_aha_instant_start(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let spec = match &self.plan.units[enemy].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::RockRebelElation {
                        charge_punchline,
                        charge_vuln_bp,
                        charge_vuln_turns,
                    } => Some((charge_punchline, charge_vuln_bp, charge_vuln_turns)),
                    _ => None,
                },
                _ => None,
            };
            let Some((charge_punchline, charge_vuln_bp, charge_vuln_turns)) = spec else {
                continue;
            };
            // MModifier_Monster_W4_Claymore_02_Status: OnListenElationTimeStart -> gain 狂奏 (Elation).
            self.units[enemy].enemy_state.aux_flag = true;
            // MModifier_Monster_W4_Claymore_02_Skill03_Aim: OnListenElationTimeStart -> cancel charge,
            // grant 10 Punchline, apply +40% Vulnerability for 2 turns, restore OneMorePerTurn & AIFlag = 2.
            if self.units[enemy].enemy_state.enhanced_state {
                let expires_after_turn = self.units[enemy]
                    .normal_turns
                    .saturating_add(charge_vuln_turns);
                let state = &mut self.units[enemy].enemy_state;
                state.enhanced_state = false;
                state.ai_flag = 2;
                state.extra_action_enabled = true;
                state.temp_vulnerability_bp = charge_vuln_bp;
                state.temp_vulnerability_expires_after_turn = expires_after_turn;
                self.emit(
                    EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                    Some(enemy),
                    Some(enemy),
                );
                self.emit(
                    EventKind::StatusApplied(StatusKind::Vulnerability),
                    Some(enemy),
                    Some(enemy),
                );
                self.grant_punchline_from_enemy(enemy, charge_punchline);
            }
        }
    }

    pub(in crate::battle) fn resolve_rock_rebel_sweep(
        &mut self,
        actor: usize,
        from_right: bool,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        let living: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit))
            .collect();
        let targets: Vec<_> = if from_right {
            living
                .into_iter()
                .rev()
                .take(3)
                .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                .collect()
        } else {
            living
                .into_iter()
                .take(3)
                .map(|unit| (unit, multiplier_bp, sp_hit_milli))
                .collect()
        };
        if let Some(&(primary, _, _)) = targets.first() {
            self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
        }
    }

    pub(in crate::battle) fn resolve_peacock_color_followup(
        &mut self,
        actor: usize,
        targets: &[usize],
        pigment: Element,
    ) {
        let (extra_mult_bp, diff_bonus_bp) = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::PalettePeacock {
                    color_extra_multiplier_bp,
                    color_diff_dmg_bonus_bp,
                    ..
                } => (color_extra_multiplier_bp, color_diff_dmg_bonus_bp),
                _ => return,
            },
            _ => return,
        };
        for &target in targets {
            if self.units[actor].hp == 0 || self.units[target].hp == 0 {
                continue;
            }
            let mismatch = self.plan.units[target]
                .combat_type
                .is_none_or(|kind| kind.element != pigment);
            if mismatch {
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = self.units[actor]
                    .enemy_state
                    .enhanced_damage_bonus_bp
                    .saturating_add(diff_bonus_bp);
            }
            self.strike(
                actor,
                target,
                DamageKind::Additional,
                Hit {
                    element: pigment,
                    multiplier_bp: extra_mult_bp,
                    toughness: 0,
                    origin: None,
                    scale: DamageScale::Attack,
                },
            );
            if mismatch {
                self.units[actor].enemy_state.enhanced_damage_bonus_bp = self.units[actor]
                    .enemy_state
                    .enhanced_damage_bonus_bp
                    .saturating_sub(diff_bonus_bp);
            }
        }
    }

    pub(in crate::battle) fn notify_enemies_elation_skill_used(&mut self) {
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp > 0 {
                self.switch_magical_troupe_to_sun(enemy, true);
            }
        }
    }

    pub(in crate::battle) fn switch_magical_troupe_to_sun(
        &mut self,
        enemy: usize,
        apply_delay: bool,
    ) {
        let (sun_punchline, sun_self_delay_bp) = match &self.plan.units[enemy].kit {
            Kit::OfficialEnemy(kit) => match kit.passive {
                EnemyPassiveKind::MagicalTroupeWeather {
                    sun_punchline,
                    sun_self_delay_bp,
                    ..
                } => (sun_punchline, sun_self_delay_bp),
                _ => return,
            },
            _ => return,
        };
        let state = &mut self.units[enemy].enemy_state;
        if state.enhanced_state || state.aux_flag {
            return;
        }
        state.enhanced_state = true;
        state.aux_flag = true;
        self.emit(
            EventKind::StatusApplied(StatusKind::EnemyEnhanced),
            Some(enemy),
            Some(enemy),
        );
        if sun_punchline > 0 {
            self.add_punchline(enemy, sun_punchline);
        }
        if apply_delay && self.units[enemy].hp > 0 && sun_self_delay_bp > 0 {
            self.delay_action(enemy, enemy, sun_self_delay_bp);
        }
    }

    pub(in crate::battle) fn on_official_enemy_allow_action(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
    ) {
        if self.dispatch_enemy_allow_action(actor, kit) {
            return;
        }
        if self.units[actor]
            .enemy_state
            .stealth_break_vuln_pending_clear
        {
            self.units[actor]
                .enemy_state
                .stealth_break_vuln_pending_clear = false;
            let had_vuln = self.units[actor].enemy_state.incoming_vulnerability_bp > 0;
            self.units[actor].enemy_state.incoming_vulnerability_bp = 0;
            if had_vuln {
                self.emit(
                    EventKind::StatusExpired(StatusKind::Vulnerability),
                    Some(actor),
                    Some(actor),
                );
            }
        }
        if matches!(
            kit.selector,
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(
                crate::battle::enemy::jarilo::Ai::Fragmentum(
                    crate::battle::enemy::jarilo::fragmentum::Ai::FrigidProwler
                )
            ))
        ) {
            self.remove_debuff(actor, actor, DebuffKind::DefenseDown);
        }
        if matches!(kit.passive, EnemyPassiveKind::SanctionRate { .. })
            && self.units[actor].enemy_state.aux_flag
            && !self.units[actor].enemy_state.enhanced_state
            && self.units[actor].toughness > 0
            && !self.is_crowd_controlled(actor)
        {
            self.units[actor].enemy_state.aux_flag = false;
            self.enter_sanction_mode(actor);
        }
        if matches!(
            kit.selector,
            EnemyActionSelector::Elite(EliteAiKind::Amphoreus(
                crate::battle::enemy::amphoreus::Ai::Minions(
                    crate::battle::enemy::amphoreus::minions::Ai::Scholar
                )
            ))
        ) {
            self.clear_scholar_preach_from(actor);
        }
        if matches!(kit.passive, EnemyPassiveKind::AventurineBoss { .. })
            && self.units[actor].enemy_state.aventurine_gamble_active
        {
            self.resolve_aventurine_gamble(actor);
        }
        let zandar_heal_bp = self.units[actor]
            .enemy_state
            .dispellable_buffs
            .iter()
            .find_map(|buff| match *buff {
                EnemyBuffKind::ZandarPotentialRealized {
                    turn_start_heal_bp, ..
                } => Some(turn_start_heal_bp),
                _ => None,
            })
            .unwrap_or(0);
        if zandar_heal_bp > 0 && self.units[actor].hp > 0 {
            let heal = percentage_of(self.effective_max_hp(actor), zandar_heal_bp);
            if heal > 0 {
                self.restore_hp_unmodified(actor, actor, heal);
            }
        }
        self.on_official_enemy_allow_action_late(actor, kit);
    }

    pub(in crate::battle) fn on_official_enemy_allow_action_late(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
    ) {
        if matches!(kit.passive, EnemyPassiveKind::ApoliFallenBlood { .. }) {
            let allies: Vec<_> = self.allies().collect();
            for ally in allies {
                if self.units[ally].apoli_phantom_turns > 0 {
                    self.units[ally].apoli_phantom_turns -= 1;
                    if self.units[ally].apoli_phantom_turns == 0 {
                        self.units[ally].departed = false;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::Imprisoned),
                            Some(actor),
                            Some(ally),
                        );
                    }
                }
            }
        }
        if matches!(kit.passive, EnemyPassiveKind::JudgeOfOblivionPassive { .. })
            && self.units[actor]
                .enemy_state
                .judge_of_oblivion_charge01_turns
                > 0
        {
            let target_alive = self.units[actor]
                .enemy_state
                .judge_of_oblivion_charge01_target
                .is_some_and(|unit| self.can_enemy_target(unit));
            if target_alive {
                let state = &mut self.units[actor].enemy_state;
                let next = state.judge_of_oblivion_next_attack_flag;
                state.judge_of_oblivion_attack_flag = next;
                state.judge_of_oblivion_next_attack_flag = if next == 1 { 2 } else { 1 };
            } else {
                let state = &mut self.units[actor].enemy_state;
                state.judge_of_oblivion_charge01_turns = 0;
                state.judge_of_oblivion_charge01_target = None;
                state.judge_of_oblivion_attack_flag = 0;
                state.speed_ratio_bonus_bp = 0;
            }
        }
        if matches!(kit.passive, EnemyPassiveKind::StarcrusherCarapace { .. })
            && self.units[actor].enemy_state.enhanced_state
        {
            // 【增殖】 lasts until Starcrusher Swarm King's next action.
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.damage_reduction_bp = 0;
            state.aux_flag = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        if let EnemyPassiveKind::AsStarcrusherBoss {
            turn_end_eggs,
            max_eggs,
            ..
        } = kit.passive
            && self.units[actor].hp > 0
            && self.units[actor].toughness > 0
        {
            let state = &mut self.units[actor].enemy_state;
            state.as_starcrusher_eggs = state
                .as_starcrusher_eggs
                .saturating_add(turn_end_eggs)
                .min(max_eggs);
        }
        if let EnemyPassiveKind::JuvenileStingSplit {
            split_delay_ratio_bp,
            ..
        }
        | EnemyPassiveKind::SamJuvenileSting {
            split_delay_ratio_bp,
            ..
        } = kit.passive
            && self.units[actor].hp > 0
            && self.units[actor].toughness > 0
            && !self.is_crowd_controlled(actor)
        {
            let state = &mut self.units[actor].enemy_state;
            if state.aux_counter > 0 {
                state.aux_counter -= 1;
            }
            if state.aux_counter == 0 {
                let break_recover = state.aux_flag;
                let living_enemies = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if living_enemies < 5 && !break_recover {
                    self.units[actor].enemy_state.aux_counter = 2;
                    if matches!(kit.passive, EnemyPassiveKind::SamJuvenileSting { .. }) {
                        self.summon_specific_enemy(actor, "8022012", Some(split_delay_ratio_bp));
                    } else {
                        self.summon_official_enemies(actor, 1, false, &[split_delay_ratio_bp]);
                    }
                } else {
                    self.units[actor].enemy_state.aux_counter = 1;
                }
            }
        }
    }

    pub(in crate::battle) fn activate_dormant_summon(
        &mut self,
        actor: usize,
        slot: usize,
        inherit_current_hp: bool,
        delay_ratio_bp: Option<u32>,
    ) {
        let caster_hp = self.units[actor].hp;
        let plan = &self.plan.units[slot];
        let max_hp = plan.stats.hp;
        let spawn_hp = if inherit_current_hp {
            caster_hp.min(max_hp).max(1)
        } else {
            max_hp
        };
        let max_toughness = plan.kit.max_toughness();
        let delay_bp = delay_ratio_bp
            .filter(|&bp| bp > 0)
            .unwrap_or_else(|| plan.kit.initial_delay_ratio_bp());
        let initial_gauge = u64::try_from(u128::from(GAUGE_FULL) * u128::from(delay_bp) / 10_000)
            .unwrap_or(GAUGE_FULL);
        let mut runtime = match &plan.kit {
            Kit::OfficialEnemy(kit) => kit.init_runtime_state(),
            _ => Default::default(),
        };
        let has_initial_buffs = !runtime.dispellable_buffs.is_empty();
        runtime.dormant_summon = true;
        runtime.summon_owner = Some(actor);
        let state = &mut self.units[slot];
        state.hp = spawn_hp;
        state.toughness = max_toughness;
        state.gauge_quanta = initial_gauge;
        state.departed = false;
        state.advanced_to_front = false;
        state.frozen = None;
        state.debuffs.clear();
        state.skill_dots.clear();
        state.break_dots.clear();
        state.shocks.clear();
        state.entanglement = None;
        state.enemy_state = runtime;
        if has_initial_buffs {
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(slot),
                Some(slot),
            );
        }
        // 8033020 「灯塔」 OnListenCharacterCreate: any enemy spawned while Beacon is in Charge
        // inherits Protect_Weakness (toughness_locked) and Enhanced DR matching current Honor layers.
        if let Some((beacon, layers, dr_per_layer_bp)) = self.active_beacon_charge() {
            let _ = beacon;
            self.units[slot].enemy_state.toughness_locked = true;
            self.units[slot].enemy_state.beacon_enhanced_dr_bp =
                u32::from(layers).saturating_mul(dr_per_layer_bp);
        }
        // 8024011 PassiveSkill01 传衍信息素: whenever a Swarm bug is spawned while True Sting is alive,
        // all living Swarm units gain +1 stack of +8% DMG dealt (only 1 Pheromone aura active).
        let spawned_is_swarm = matches!(
            &self.plan.units[slot].kit,
            Kit::OfficialEnemy(other)
                if matches!(other.enemy_id.as_str(), "8022010" | "8022020" | "8022030")
        );
        if spawned_is_swarm {
            self.trigger_true_sting_pheromone();
        }
    }

    pub(in crate::battle) fn enemy_damage_hit(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        multiplier_bp: u32,
        sp_hit_milli: u32,
    ) {
        if self.units[target].hp == 0 {
            return;
        }
        self.strike(
            actor,
            target,
            DamageKind::Direct,
            Hit {
                element,
                multiplier_bp,
                toughness: 0,
                origin: None,
                scale: DamageScale::Attack,
            },
        );
        if self.units[target].hp > 0 && sp_hit_milli > 0 {
            self.gain_energy(actor, target, sp_hit_milli);
        }
    }

    pub(in crate::battle) fn random_party_target_matching<F>(
        &mut self,
        mut predicate: F,
    ) -> Option<usize>
    where
        F: FnMut(&Self, usize) -> bool,
    {
        let candidates: Vec<_> = self
            .party_units()
            .filter(|&unit| self.can_enemy_target(unit) && predicate(self, unit))
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let idx = self.random_index(candidates.len());
        Some(candidates[idx])
    }

    pub(in crate::battle) fn eater_dirty_hp_ratio_bp(&self, target: usize) -> u32 {
        self.enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .filter_map(|unit| self.units[unit].enemy_state.eater_devour)
            .filter(|devour| devour.victim == target && devour.max_count > 0)
            .map(|devour| {
                devour.dirty_hp_ratio_bp * u32::from(devour.count) / u32::from(devour.max_count)
            })
            .fold(0, u32::saturating_add)
    }

    pub(in crate::battle) fn eater_stolen_attack_from(&self, target: usize) -> u32 {
        self.enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .filter_map(|unit| self.units[unit].enemy_state.eater_devour)
            .filter(|devour| devour.victim == target && devour.max_count > 0)
            .map(|devour| devour.stolen_atk * u32::from(devour.count) / u32::from(devour.max_count))
            .fold(0, u32::saturating_add)
    }

    pub(in crate::battle) fn is_ally_devoured_by_eater(&self, target: usize) -> bool {
        self.enemies()
            .filter(|&unit| self.units[unit].hp > 0)
            .any(|unit| {
                self.units[unit]
                    .enemy_state
                    .eater_devour
                    .is_some_and(|devour| devour.victim == target)
            })
    }

    pub(in crate::battle) fn has_eater_devour_target(&self, actor: usize) -> bool {
        if let Some(taunter) = self.taunted_enemy_source(actor) {
            return self.allies().contains(&taunter)
                && self.can_enemy_target(taunter)
                && !self.is_ally_devoured_by_eater(taunter);
        }
        self.allies()
            .any(|unit| self.can_enemy_target(unit) && !self.is_ally_devoured_by_eater(unit))
    }

    pub(in crate::battle) fn select_eater_devour_target(&mut self, actor: usize) -> Option<usize> {
        // Skill02 AllowEnemyServant=Forbidden, excludes allies already holding Ate.
        if let Some(taunter) = self.taunted_enemy_source(actor) {
            if self.allies().contains(&taunter)
                && self.can_enemy_target(taunter)
                && !self.is_ally_devoured_by_eater(taunter)
            {
                return Some(taunter);
            }
            return None;
        }
        let candidates: Vec<_> = self
            .allies()
            .filter(|&unit| self.can_enemy_target(unit) && !self.is_ally_devoured_by_eater(unit))
            .collect();
        if candidates.is_empty() {
            return None;
        }
        let idx = self.random_index(candidates.len());
        Some(candidates[idx])
    }
}
