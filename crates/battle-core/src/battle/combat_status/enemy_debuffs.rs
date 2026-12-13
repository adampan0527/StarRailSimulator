//! Enemy-specific debuff marks, control states, edicts, and expiration helpers.

use crate::{EventKind, StatusKind};

use super::{
    super::{Battle, support},
    Debuff, DebuffKind, EdictRule,
};

impl Battle<'_> {
    pub(in crate::battle) fn taunted_enemy_source(&self, unit: usize) -> Option<usize> {
        let enemies = self.enemies();
        self.units[unit].debuffs.iter().find_map(|status| {
            (status.kind == DebuffKind::Taunt
                && enemies.contains(&status.source)
                && self.is_targetable(status.source))
            .then_some(status.source)
        })
    }

    pub(in crate::battle) fn clear_taunt_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            self.remove_debuff(source, target, DebuffKind::Taunt);
        }
    }

    pub(in crate::battle) fn has_thunderwoe_mark(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::ThunderwoeMark)
    }

    pub(in crate::battle) fn has_thunderwoe_mark_from(&self, source: usize, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.source == source && status.kind == DebuffKind::ThunderwoeMark)
    }

    pub(in crate::battle) fn apply_thunderwoe_mark(
        &mut self,
        source: usize,
        target: usize,
    ) -> bool {
        self.store_debuff(source, target, DebuffKind::ThunderwoeMark, 0, None)
    }

    pub(in crate::battle) fn clear_thunderwoe_marks_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            self.remove_debuff(source, target, DebuffKind::ThunderwoeMark);
        }
    }

    pub(in crate::battle) fn apply_team_target_lock(
        &mut self,
        source: usize,
        target: usize,
        vulnerability_bp: u32,
    ) -> bool {
        self.store_debuff(
            source,
            target,
            DebuffKind::TeamTargetLock,
            vulnerability_bp,
            None,
        )
    }

    pub(in crate::battle) fn clear_team_target_lock_from(
        &mut self,
        source: usize,
        target: Option<usize>,
    ) {
        let targets: Vec<_> = match target {
            Some(unit) => vec![unit],
            None => self.party_units().collect(),
        };
        for unit in targets {
            self.remove_debuff(source, unit, DebuffKind::TeamTargetLock);
        }
    }

    pub(in crate::battle) fn team_locked_ally(&self) -> Option<usize> {
        self.party_units().find(|&unit| {
            self.can_enemy_target(unit)
                && self.units[unit]
                    .debuffs
                    .iter()
                    .any(|status| status.kind == DebuffKind::TeamTargetLock)
        })
    }

    pub(in crate::battle) fn apply_detonate_mark(
        &mut self,
        source: usize,
        target: usize,
        multiplier_bp: u32,
        charges: u8,
        turns: u32,
    ) -> bool {
        self.apply_debuff(
            source,
            target,
            DebuffKind::DetonateMark { charges },
            multiplier_bp,
            turns,
        )
    }

    pub(in crate::battle) fn has_outrage(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::Outrage)
    }

    pub(in crate::battle) fn dominated_info(&self, target: usize) -> Option<(usize, u32)> {
        self.units[target].debuffs.iter().find_map(|status| {
            if let DebuffKind::Dominated { damage_ratio_bp } = status.kind {
                Some((status.source, damage_ratio_bp))
            } else {
                None
            }
        })
    }

    pub(in crate::battle) fn apply_swarm_vulnerability(
        &mut self,
        source: usize,
        target: usize,
        stacks_added: u8,
        per_stack_bp: u32,
        max_stacks: u8,
        turns: u32,
    ) -> bool {
        if self.immune_to_debuffs(target) || self.units[target].hp == 0 || stacks_added == 0 {
            return false;
        }
        let expires = self.units[target].normal_turns.saturating_add(turns);
        if let Some(existing) = self.units[target]
            .debuffs
            .iter_mut()
            .find(|status| matches!(status.kind, DebuffKind::SwarmVulnerability { .. }))
        {
            if let DebuffKind::SwarmVulnerability {
                per_stack_bp: existing_per_stack,
                max_stacks: existing_max,
                stacks,
            } = &mut existing.kind
            {
                let cap = (*existing_max).max(max_stacks);
                *existing_max = cap;
                *existing_per_stack = per_stack_bp;
                *stacks = stacks.saturating_add(stacks_added).min(cap);
                existing.bp = u32::from(*stacks).saturating_mul(per_stack_bp);
                existing.source = source;
                existing.expires_after_turn = Some(expires);
            }
        } else {
            let initial_stacks = stacks_added.min(max_stacks.max(1));
            self.units[target].debuffs.push(Debuff {
                source,
                kind: DebuffKind::SwarmVulnerability {
                    per_stack_bp,
                    max_stacks,
                    stacks: initial_stacks,
                },
                bp: u32::from(initial_stacks).saturating_mul(per_stack_bp),
                expires_after_turn: Some(expires),
            });
        }
        self.record_enemy_debuff(target);
        self.emit(
            EventKind::StatusApplied(StatusKind::Vulnerability),
            Some(source),
            Some(target),
        );
        true
    }

    pub(in crate::battle) fn has_entanglement(&self, target: usize) -> bool {
        self.units[target].entanglement.is_some()
    }
    pub(in crate::battle) fn expire_sublimation(&mut self, target: usize) -> bool {
        // Sublimation expires before the enemy's turn-opening effects.
        let mut blocks_action = false;
        while let Some(status) = self.units[target]
            .debuffs
            .iter()
            .find(|status| matches!(status.kind, DebuffKind::Sublimation { .. }))
            .copied()
        {
            blocks_action |= status.kind.is_control();
            self.remove_debuff(status.source, target, status.kind);
        }
        blocks_action
    }

    pub(in crate::battle) fn consume_strong_reverberation(&mut self, target: usize) -> bool {
        let mut skipped = false;
        while let Some(status) = self.units[target]
            .debuffs
            .iter()
            .find(|status| {
                status.kind == DebuffKind::StrongReverberation
                    && status.expires_after_turn.is_some()
            })
            .copied()
        {
            skipped = true;
            self.remove_debuff(status.source, target, status.kind);
        }
        if self.units[target].debuffs.iter().any(|status| {
            status.kind == DebuffKind::StrongReverberation && status.expires_after_turn.is_none()
        }) {
            skipped = true;
        }
        if skipped {
            self.reset_gauge(target);
        }
        skipped
    }

    pub(in crate::battle) fn trigger_reverberation_on_hit(
        &mut self,
        source: usize,
        target: usize,
    ) -> bool {
        let Some(status) = self.units[target]
            .debuffs
            .iter()
            .find(|status| status.kind == DebuffKind::Reverberation)
            .copied()
        else {
            return false;
        };
        self.remove_debuff(status.source, target, status.kind);
        let applied = self.apply_debuff(source, target, DebuffKind::StrongReverberation, 0, 1);
        if applied {
            if let Ok(delay_bp) = u16::try_from(status.bp)
                && delay_bp > 0
            {
                self.delay_action(source, target, delay_bp);
            }
            self.notify_enemies_strong_reverberation(target);
        }
        applied
    }

    pub(in crate::battle) fn has_strong_reverberation(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::StrongReverberation)
    }

    pub(in crate::battle) fn has_reverberation_or_strong(&self, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            matches!(
                status.kind,
                DebuffKind::Reverberation | DebuffKind::StrongReverberation
            )
        })
    }

    pub(in crate::battle) fn clear_strong_reverberation(&mut self, target: usize) {
        let sources: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::StrongReverberation)
            .map(|status| status.source)
            .collect();
        for source in sources {
            self.remove_debuff(source, target, DebuffKind::StrongReverberation);
        }
    }

    pub(in crate::battle) fn has_skill_imprisonment_from(
        &self,
        source: usize,
        target: usize,
    ) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.source == source && status.kind == DebuffKind::SkillImprisonment)
    }

    pub(in crate::battle) fn has_any_imprisonment(&self, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            matches!(
                status.kind,
                DebuffKind::SkillImprisonment | DebuffKind::BreakImprisonment
            )
        })
    }

    pub(in crate::battle) fn apply_deep_freeze(
        &mut self,
        source: usize,
        target: usize,
        slow_per_stack_bp: u16,
        ice_res_down_per_stack_bp: u16,
        max_stacks: u8,
    ) -> bool {
        if self.units[target].hp == 0 || self.resists_debuff(target) {
            return false;
        }
        let existing_stacks = self.units[target]
            .debuffs
            .iter()
            .find_map(|status| match status.kind {
                DebuffKind::DeepFreeze { stacks, .. } if status.source == source => Some(stacks),
                _ => None,
            })
            .unwrap_or(0);
        let next_stacks = existing_stacks.saturating_add(1).min(max_stacks.max(1));
        self.store_debuff(
            source,
            target,
            DebuffKind::DeepFreeze {
                stacks: next_stacks,
                slow_per_stack_bp,
                ice_res_down_per_stack_bp,
                max_stacks,
            },
            u32::from(next_stacks).saturating_mul(u32::from(slow_per_stack_bp)),
            None,
        )
    }

    pub(in crate::battle) fn apply_alien_dream(
        &mut self,
        source: usize,
        target: usize,
        vuln_bp: u32,
        heal_ratio_bp: u16,
        turns: u32,
    ) -> bool {
        self.apply_debuff(
            source,
            target,
            DebuffKind::AlienDream { heal_ratio_bp },
            vuln_bp,
            turns,
        )
    }

    pub(in crate::battle) fn has_alien_dream(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| matches!(status.kind, DebuffKind::AlienDream { .. }))
    }

    pub(in crate::battle) fn wake_alien_dream(&mut self, target: usize) {
        let matching: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter(|status| matches!(status.kind, DebuffKind::AlienDream { .. }))
            .map(|status| (status.source, status.kind))
            .collect();
        for (source, kind) in matching {
            self.remove_debuff(source, target, kind);
        }
    }

    pub(in crate::battle) fn process_ally_alien_dream_turn_start(&mut self, target: usize) -> bool {
        let Some(heal_ratio_bp) = self.units[target]
            .debuffs
            .iter()
            .find_map(|status| match status.kind {
                DebuffKind::AlienDream { heal_ratio_bp } => Some(heal_ratio_bp),
                _ => None,
            })
        else {
            return false;
        };
        if heal_ratio_bp > 0 && self.units[target].hp > 0 {
            let heal =
                support::percentage_of(self.effective_max_hp(target), u32::from(heal_ratio_bp));
            self.heal_unit(target, target, heal);
        }
        self.reset_gauge(target);
        true
    }

    pub(in crate::battle) fn apply_edict(
        &mut self,
        source: usize,
        target: usize,
        rule: EdictRule,
        turns: u32,
    ) -> bool {
        self.store_debuff(source, target, DebuffKind::Edict(rule), 0, Some(turns))
    }

    pub(in crate::battle) fn clear_edicts_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            let matching: Vec<_> = self.units[target]
                .debuffs
                .iter()
                .filter(|status| {
                    status.source == source && matches!(status.kind, DebuffKind::Edict(_))
                })
                .map(|status| status.kind)
                .collect();
            for kind in matching {
                self.remove_debuff(source, target, kind);
            }
        }
    }

    pub(in crate::battle) fn has_active_edict_from(&self, source: usize) -> bool {
        self.party_units().any(|unit| {
            self.units[unit].hp > 0
                && self.units[unit].debuffs.iter().any(|status| {
                    status.source == source && matches!(status.kind, DebuffKind::Edict(_))
                })
        })
    }

    pub(in crate::battle) fn consume_edict(
        &mut self,
        target: usize,
        source: usize,
        rule: EdictRule,
    ) -> bool {
        let has = self.units[target]
            .debuffs
            .iter()
            .any(|status| status.source == source && status.kind == DebuffKind::Edict(rule));
        if has {
            self.remove_debuff(source, target, DebuffKind::Edict(rule));
        }
        has
    }

    pub(in crate::battle) fn active_edict_sources(
        &self,
        target: usize,
        rule: EdictRule,
    ) -> Vec<usize> {
        self.units[target]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::Edict(rule))
            .map(|status| status.source)
            .collect()
    }

    pub(in crate::battle) fn apply_prana_siphon(
        &mut self,
        source: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) -> bool {
        let applied = self.apply_debuff(source, target, DebuffKind::PranaSiphon, bp, turns);
        if applied {
            let new_max = self.effective_max_hp(target);
            if self.units[target].hp > new_max {
                self.units[target].hp = new_max;
            }
        }
        applied
    }

    pub(in crate::battle) fn prana_siphon_reduction_bp(&self, target: usize) -> u32 {
        self.units[target]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::PranaSiphon)
            .map(|status| status.bp)
            .fold(0, u32::saturating_add)
    }

    pub(in crate::battle) fn apply_terrified(&mut self, source: usize, target: usize) -> bool {
        if self.has_terrified_or_fear(target) {
            return false;
        }
        self.store_debuff(source, target, DebuffKind::Terrified, 2, None)
    }

    pub(in crate::battle) fn clear_terrified_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            self.remove_debuff(source, target, DebuffKind::Terrified);
        }
    }

    pub(in crate::battle) fn cleanse_terrified_on_attack(
        &mut self,
        attacker: usize,
        attacked: &[usize],
    ) {
        let sources: Vec<_> = self.units[attacker]
            .debuffs
            .iter()
            .filter(|status| {
                status.kind == DebuffKind::Terrified && attacked.contains(&status.source)
            })
            .map(|status| status.source)
            .collect();
        for source in sources {
            self.remove_debuff(source, attacker, DebuffKind::Terrified);
        }
    }

    pub(in crate::battle) fn has_terrified_or_fear(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| matches!(status.kind, DebuffKind::Terrified | DebuffKind::Fear))
    }

    pub(in crate::battle) fn process_ally_fear_turn_start(&mut self, target: usize) -> bool {
        // 1. Existing Fear: expires at the start of the next turn after skipping 1 turn.
        let mut active_fear_pending_skip = false;
        let mut expired_fear_sources = Vec::new();
        for status in &mut self.units[target].debuffs {
            if status.kind == DebuffKind::Fear {
                if status.bp > 0 {
                    status.bp = 0;
                    active_fear_pending_skip = true;
                } else {
                    expired_fear_sources.push(status.source);
                }
            }
        }
        if active_fear_pending_skip {
            self.reset_gauge(target);
            return true;
        }
        for source in expired_fear_sources {
            self.remove_debuff(source, target, DebuffKind::Fear);
        }

        // 2. Terrified countdown (2 -> 1 on Turn 1; escalates to Fear on Turn 2 start).
        let mut escalating_sources = Vec::new();
        for status in &mut self.units[target].debuffs {
            if status.kind == DebuffKind::Terrified {
                if status.bp <= 1 {
                    escalating_sources.push(status.source);
                } else {
                    status.bp -= 1;
                }
            }
        }
        let mut skipped = false;
        for source in escalating_sources {
            self.remove_debuff(source, target, DebuffKind::Terrified);
            // bp = 0 marks that this turn is being skipped now while Fear remains until next turn start.
            // turns = 2 keeps Fear alive past finish_turn of this skipped turn while remaining dispellable.
            if self.apply_debuff(source, target, DebuffKind::Fear, 0, 2) {
                skipped = true;
            }
        }
        if skipped {
            self.reset_gauge(target);
        }
        skipped
    }

    pub(in crate::battle) fn expire_debuffs(&mut self, target: usize) {
        let state = &mut self.units[target];
        let turns = state.normal_turns;
        let expired: Vec<_> = state
            .debuffs
            .extract_if(.., |status| {
                status.expires_after_turn.is_some_and(|end| end <= turns)
            })
            .collect();
        for status in expired {
            self.emit(
                EventKind::StatusExpired(status.kind.status()),
                Some(status.source),
                Some(target),
            );
        }
    }

    pub(in crate::battle) fn remove_debuff(
        &mut self,
        source: usize,
        target: usize,
        kind: DebuffKind,
    ) {
        let debuffs = &mut self.units[target].debuffs;
        let previous_len = debuffs.len();
        debuffs.retain(|status| status.source != source || status.kind != kind);
        if debuffs.len() < previous_len {
            self.emit(
                EventKind::StatusExpired(kind.status()),
                Some(source),
                Some(target),
            );
        }
    }
}
