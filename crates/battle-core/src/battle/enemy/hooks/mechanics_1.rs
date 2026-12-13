//! Official enemy turn lifecycle and shared mechanic helpers (batch 1).

use crate::EventKind;
use crate::StatusKind;
use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EliteAiKind;
use crate::battle::enemy::EnemyActionSelector;
use crate::battle::enemy::EnemyBuffKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::battle::enemy::EnemySkillAction;
use crate::battle::enemy::OfficialEnemyKit;
use crate::fixture::Element;

impl Battle<'_> {
    pub(in crate::battle) fn blast_enemy_targets(
        &self,
        primary: usize,
        main_multiplier_bp: u32,
        adjacent_multiplier_bp: u32,
        main_sp_hit_milli: u32,
        adjacent_sp_hit_milli: u32,
    ) -> Vec<(usize, u32, u32)> {
        let mut targets = vec![(primary, main_multiplier_bp, main_sp_hit_milli)];
        if primary < self.plan.ally_count {
            if let Some(left) = primary.checked_sub(1)
                && self.can_enemy_target(left)
            {
                targets.push((left, adjacent_multiplier_bp, adjacent_sp_hit_milli));
            }
            let right = primary + 1;
            if right < self.plan.ally_count && self.can_enemy_target(right) {
                targets.push((right, adjacent_multiplier_bp, adjacent_sp_hit_milli));
            }
        }
        targets
    }

    pub(in crate::battle) fn count_enemy_passive_dot_targets(
        &self,
        kit: &OfficialEnemyKit,
        targets: &[usize],
    ) -> usize {
        match kit.passive {
            EnemyPassiveKind::SearingMelt { .. } => targets
                .iter()
                .filter(|&&unit| self.has_elemental_dot(unit, Element::Fire))
                .count(),
            EnemyPassiveKind::StormbringerWindBuff { .. } => targets
                .iter()
                .filter(|&&unit| self.has_elemental_dot(unit, Element::Wind))
                .count(),
            _ => 0,
        }
    }

    pub(in crate::battle) fn apply_enemy_after_attack_passive(
        &mut self,
        actor: usize,
        kit: &OfficialEnemyKit,
        dot_hits: usize,
    ) {
        if self.units[actor].hp == 0 {
            return;
        }
        if matches!(
            kit.selector,
            EnemyActionSelector::Elite(EliteAiKind::Jarilo(
                crate::battle::enemy::jarilo::Ai::Fragmentum(
                    crate::battle::enemy::jarilo::fragmentum::Ai::SearingProwler
                )
            ))
        ) {
            self.units[actor].enemy_state.aux_flag = false;
        }
        if dot_hits == 0 {
            return;
        }
        match kit.passive {
            EnemyPassiveKind::SearingMelt {
                damage_per_stack_bp,
                max_stacks,
                turns,
            } => {
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                self.units[actor].enemy_state.add_temp_damage_stack(
                    damage_per_stack_bp,
                    max_stacks,
                    expires,
                );
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
            EnemyPassiveKind::StormbringerWindBuff {
                attack_per_stack_bp,
                max_stacks,
                turns,
            } => {
                let expires = self.units[actor].normal_turns.saturating_add(turns);
                for _ in 0..dot_hits {
                    self.units[actor].enemy_state.add_temp_attack_stack(
                        attack_per_stack_bp,
                        max_stacks,
                        expires,
                    );
                }
                self.emit(
                    EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                    Some(actor),
                    Some(actor),
                );
            }
            _ => {}
        }
    }

    pub(in crate::battle) fn notify_enemies_ally_skill(&mut self, ally: usize) {
        if !self.can_enemy_target(ally) {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0 {
                continue;
            }
            let is_monitor = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::MaleficApeGustoMonitor
            );
            if !is_monitor || self.units[enemy].enemy_state.aux_counter == 0 {
                continue;
            }
            let previous = self.units[enemy].enemy_state.locked_target;
            if previous == Some(ally) {
                continue;
            }
            self.units[enemy].enemy_state.locked_target = Some(ally);
            if let Some(old) = previous {
                self.emit(
                    EventKind::StatusExpired(StatusKind::TargetLock),
                    Some(enemy),
                    Some(old),
                );
            }
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(enemy),
                Some(ally),
            );
        }
    }

    pub(in crate::battle) fn notify_enemies_strong_reverberation(&mut self, ally: usize) {
        if !self.can_enemy_target(ally) {
            return;
        }
        let enemies: Vec<_> = self.enemies().collect();
        for enemy in enemies {
            if self.units[enemy].hp == 0
                || self.units[enemy].toughness == 0
                || self.is_crowd_controlled(enemy)
            {
                continue;
            }
            let is_envoy = matches!(
                &self.plan.units[enemy].kit,
                Kit::OfficialEnemy(kit) if kit.passive == EnemyPassiveKind::EnvoySoulLock
            );
            if !is_envoy || self.units[enemy].enemy_state.aux_flag {
                continue;
            }
            let state = &mut self.units[enemy].enemy_state;
            state.aux_flag = true;
            state.locked_target = Some(ally);
            state.extra_action_enabled = false;
            self.emit(
                EventKind::StatusApplied(StatusKind::TargetLock),
                Some(enemy),
                Some(ally),
            );
        }
    }

    pub(in crate::battle) fn expire_official_enemy_buffs(&mut self, actor: usize) {
        self.dispatch_enemy_expire_buffs(actor);
        let turns = self.units[actor].normal_turns;
        let is_grizzly = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit)
                if matches!(
                    kit.selector,
                    EnemyActionSelector::Elite(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Automaton(crate::battle::enemy::jarilo::automaton::Ai::AutomatonGrizzly)))
                )
        );
        let state = &mut self.units[actor].enemy_state;
        if state.command_mark_cd > 0 {
            state.command_mark_cd = state.command_mark_cd.saturating_sub(1);
        }
        let mut expired = false;
        if state.temp_attack_stacks > 0 && state.temp_attack_expires_after_turn <= turns {
            state.temp_attack_stacks = 0;
            state.temp_attack_per_stack_bp = 0;
            expired = true;
        }
        if state.temp_damage_stacks > 0 && state.temp_damage_expires_after_turn <= turns {
            state.temp_damage_stacks = 0;
            state.temp_damage_per_stack_bp = 0;
            if is_grizzly {
                state.enhanced_state = false;
            }
            expired = true;
        }
        let before_len = state.dispellable_buffs.len();
        state.dispellable_buffs.retain(|buff| match *buff {
            EnemyBuffKind::VagrantInspire {
                expires_after_turn, ..
            }
            | EnemyBuffKind::MaskFocusAttack {
                expires_after_turn, ..
            }
            | EnemyBuffKind::RockRebelSpeed {
                expires_after_turn, ..
            } => expires_after_turn > turns,
            EnemyBuffKind::Rebirth
            | EnemyBuffKind::RebirthAccelerate { .. }
            | EnemyBuffKind::ValkyrieWrath
            | EnemyBuffKind::ScholarPreach { .. }
            | EnemyBuffKind::FastAction
            | EnemyBuffKind::ZandarPotentialRealized { .. }
            | EnemyBuffKind::ZandarPermanentFastAction => true,
        });
        if state.dispellable_buffs.len() < before_len {
            expired = true;
        }
        let mut vuln_expired = false;
        if state.temp_vulnerability_bp > 0 && state.temp_vulnerability_expires_after_turn <= turns {
            state.temp_vulnerability_bp = 0;
            state.temp_vulnerability_expires_after_turn = 0;
            vuln_expired = true;
        }
        if state.temp_element_res_expires_after_turn > 0
            && state.temp_element_res_expires_after_turn <= turns
        {
            state.temp_element_res_delta_bp = [0; Element::COUNT];
            state.temp_element_res_expires_after_turn = 0;
        }
        if vuln_expired {
            self.emit(
                EventKind::StatusExpired(StatusKind::Vulnerability),
                Some(actor),
                Some(actor),
            );
        }
        let passive = match &self.plan.units[actor].kit {
            Kit::OfficialEnemy(kit) => kit.passive,
            _ => EnemyPassiveKind::None,
        };
        self.expire_official_enemy_passive_buffs(actor, turns, passive);
        let consumed_fast_action = if self.units[actor].hp > 0 {
            if let Some(pos) = self.units[actor]
                .enemy_state
                .dispellable_buffs
                .iter()
                .position(|buff| matches!(buff, EnemyBuffKind::FastAction))
            {
                self.units[actor].enemy_state.dispellable_buffs.remove(pos);
                expired = true;
                true
            } else if self.units[actor]
                .enemy_state
                .dispellable_buffs
                .iter()
                .any(|buff| matches!(buff, EnemyBuffKind::ZandarPermanentFastAction))
            {
                if self.units[actor].enemy_state.zandar_in_fast_action_turn {
                    self.units[actor].enemy_state.zandar_in_fast_action_turn = false;
                    false
                } else {
                    self.units[actor].enemy_state.zandar_in_fast_action_turn = true;
                    true
                }
            } else {
                false
            }
        } else {
            false
        };
        let state = &self.units[actor].enemy_state;
        if expired
            && !state.enhanced_state
            && state.total_attack_bonus_bp() == 0
            && state.total_damage_bonus_bp() == 0
            && state.dispellable_buffs.is_empty()
        {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        if consumed_fast_action {
            self.advance_ally_immediate(actor, actor);
        }
    }

    pub(in crate::battle) fn expire_official_enemy_passive_buffs(
        &mut self,
        actor: usize,
        turns: u32,
        passive: EnemyPassiveKind,
    ) {
        let state = &mut self.units[actor].enemy_state;
        let _ = (state, turns);
        match passive {
            EnemyPassiveKind::JuvenileStingSplit { .. }
            | EnemyPassiveKind::SamJuvenileSting { .. } => {
                self.units[actor].enemy_state.aux_flag = false;
                if self.units[actor].enemy_state.speed_bonus_micros > 0
                    && self.units[actor].normal_turns
                        >= self.units[actor]
                            .enemy_state
                            .temp_defense_expires_after_turn
                {
                    self.units[actor].enemy_state.speed_bonus_micros = 0;
                }
            }
            EnemyPassiveKind::WarArmor { dr_bp, .. } => {
                let state = &mut self.units[actor].enemy_state;
                let max_layers = state.effective_war_armor_max();
                if max_layers > 0 && state.war_armor_layers < max_layers {
                    state.war_armor_layers = max_layers;
                    state.damage_reduction_bp = dr_bp;
                    state.war_armor_broken_this_attack = false;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            }
            EnemyPassiveKind::NikadorBoss {
                dr_bp, titan_dr_bp, ..
            } => {
                let state = &mut self.units[actor].enemy_state;
                let max_layers = state.effective_war_armor_max();
                if max_layers > 0 && state.war_armor_layers < max_layers {
                    state.war_armor_layers = max_layers;
                    state.damage_reduction_bp = if state.nikador_titan_body_layers > 0 {
                        titan_dr_bp.max(dr_bp)
                    } else {
                        dr_bp
                    };
                    state.war_armor_broken_this_attack = false;
                    self.emit(
                        EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                        Some(actor),
                        Some(actor),
                    );
                }
            }
            EnemyPassiveKind::JudgeOfOblivionPassive { .. } => {
                let state = &mut self.units[actor].enemy_state;
                if state.judge_of_oblivion_charge01_turns > 0 {
                    state.judge_of_oblivion_charge01_turns -= 1;
                    if state.judge_of_oblivion_charge01_turns == 0 {
                        state.judge_of_oblivion_charge01_target = None;
                        state.judge_of_oblivion_attack_flag = 0;
                        state.speed_ratio_bonus_bp = 0;
                        self.emit(
                            EventKind::StatusExpired(StatusKind::SpeedUp),
                            Some(actor),
                            Some(actor),
                        );
                    }
                }
            }
            _ => {}
        }
    }

    pub(in crate::battle) fn is_official_enemy_id(&self, unit: usize, enemy_id: &str) -> bool {
        matches!(
            &self.plan.units[unit].kit,
            Kit::OfficialEnemy(kit) if kit.enemy_id == enemy_id
        )
    }

    pub(in crate::battle) fn link_supporting_fire(&mut self, actor: usize) {
        let preferred: Vec<_> = self
            .enemies()
            .filter(|&unit| {
                unit != actor
                    && self.units[unit].hp > 0
                    && !self.is_official_enemy_id(unit, "1002030")
                    && self.units[unit].enemy_state.supported_by.is_empty()
            })
            .collect();
        let candidates = if !preferred.is_empty() {
            preferred
        } else {
            self.enemies()
                .filter(|&unit| {
                    unit != actor
                        && self.units[unit].hp > 0
                        && self.units[unit].enemy_state.supported_by.is_empty()
                })
                .collect()
        };
        if let Some(&chosen) = candidates.get(self.random_index(candidates.len())) {
            let supporters = &mut self.units[chosen].enemy_state.supported_by;
            if !supporters.contains(&actor) {
                supporters.push(actor);
            }
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
            self.emit(
                EventKind::StatusApplied(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(chosen),
            );
        }
    }

    pub(in crate::battle) fn clear_supporting_fire_from(&mut self, supporter: usize) {
        let enemies: Vec<_> = self.enemies().collect();
        let mut removed_any = false;
        for unit in enemies {
            let before = self.units[unit].enemy_state.supported_by.len();
            self.units[unit]
                .enemy_state
                .supported_by
                .retain(|&id| id != supporter);
            if self.units[unit].enemy_state.supported_by.len() < before {
                removed_any = true;
            }
        }
        if removed_any {
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(supporter),
                Some(supporter),
            );
        }
    }

    pub(in crate::battle) fn trigger_supporting_fire(
        &mut self,
        attacker: usize,
        primary_target: usize,
    ) {
        if self.enemy_turn != Some(attacker) || !self.enemies().contains(&attacker) {
            return;
        }
        if !self.can_enemy_target(primary_target) {
            return;
        }
        let supporters = self.units[attacker].enemy_state.supported_by.clone();
        for supporter in supporters {
            if !self.can_enemy_target(primary_target) {
                break;
            }
            if self.units[supporter].hp == 0
                || self.units[supporter].toughness == 0
                || self.is_crowd_controlled(supporter)
            {
                continue;
            }
            let spec = match &self.plan.units[supporter].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::SupportingFire {
                        element,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    } => Some((
                        element,
                        main_multiplier_bp,
                        adjacent_multiplier_bp,
                        sp_hit_milli,
                        adjacent_sp_hit_milli,
                    )),
                    _ => None,
                },
                _ => None,
            };
            let Some((
                element,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            )) = spec
            else {
                continue;
            };
            self.units[attacker]
                .enemy_state
                .supported_by
                .retain(|&id| id != supporter);
            let targets = self.blast_enemy_targets(
                primary_target,
                main_multiplier_bp,
                adjacent_multiplier_bp,
                sp_hit_milli,
                adjacent_sp_hit_milli,
            );
            self.resolve_official_enemy_multi_hit(
                supporter,
                primary_target,
                &targets,
                element,
                None,
            );
        }
    }

    pub(in crate::battle) fn on_official_enemy_turn_start(&mut self, actor: usize) {
        if let Some(caster) = self.units[actor].enemy_state.rock_rebel_dizzy_caster.take()
            && self.units[caster].hp > 0
            && !self.units[caster].enemy_state.enhanced_state
            && self.units[caster].toughness > 0
            && !self.is_crowd_controlled(caster)
        {
            let sweep =
                match &self.plan.units[caster].kit {
                    Kit::OfficialEnemy(kit) => kit.skills.first().and_then(|skill| {
                        match skill.action {
                        EnemySkillAction::Erxiang(crate::battle::enemy::erxiang::Skill::ElitesA(
                            crate::battle::enemy::erxiang::elites_a::Skill::RockRebelSweep {
                                element,
                                multiplier_bp,
                                sp_hit_milli,
                                ..
                            },
                        )) => Some((element, multiplier_bp, sp_hit_milli)),
                        _ => None,
                    }
                    }),
                    _ => None,
                };
            if let Some((element, multiplier_bp, sp_hit_milli)) = sweep {
                let from_right = self.rng.below(2) == 1;
                self.resolve_rock_rebel_sweep(
                    caster,
                    from_right,
                    element,
                    multiplier_bp,
                    sp_hit_milli,
                );
            }
        }
        let is_magical = matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit) if matches!(kit.passive, EnemyPassiveKind::MagicalTroupeWeather { .. })
        );
        if is_magical && self.units[actor].enemy_state.enhanced_state {
            // MMonster_W5_Magical_00_Passive_ChangeToRain: OnPhase1 reverts Sun -> Rain.
            let state = &mut self.units[actor].enemy_state;
            state.enhanced_state = false;
            state.aux_flag = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(actor),
                Some(actor),
            );
        }
        // Expire Ebon Deer Skill07 (蕉覆) DEF buff & Weakness Lock at turn start.
        if self.units[actor].enemy_state.temp_defense_bonus_bp > 0
            && self.units[actor].normal_turns
                >= self.units[actor]
                    .enemy_state
                    .temp_defense_expires_after_turn
        {
            let state = &mut self.units[actor].enemy_state;
            state.temp_defense_bonus_bp = 0;
            state.temp_defense_expires_after_turn = 0;
            if !state.yanqing_sword_formation_active {
                state.toughness_locked = false;
            }
        }
        // Hoolay SkillP03 (听我孤嚎，群狼追从): periodically summon Borisin wolves when < 5 enemies.
        if let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit
            && let EnemyPassiveKind::HoolayWarhead { wolf_delay_bp, .. } = kit.passive
            && self.units[actor].hp > 0
        {
            if self.units[actor].enemy_state.hoolay_summon_cd == 0 {
                let living_enemies = self
                    .enemies()
                    .filter(|&unit| self.units[unit].hp > 0)
                    .count();
                if living_enemies < 5 {
                    self.summon_hoolay_wolves(actor, wolf_delay_bp);
                    self.units[actor].enemy_state.hoolay_summon_cd = 2;
                }
            } else {
                self.units[actor].enemy_state.hoolay_summon_cd = self.units[actor]
                    .enemy_state
                    .hoolay_summon_cd
                    .saturating_sub(1);
            }
        }
        self.as_immortal_on_enemy_turn_start(actor);
    }
}
