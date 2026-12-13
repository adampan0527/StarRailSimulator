//! Debuff types, application, queries, cleansing, and dispelling for [`super::Battle`].

mod enemy_debuffs;
mod periodic_effects;

use crate::{Action, EventKind, StatusKind, fixture::Element};

use super::Battle;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum EdictRule {
    AttackCaster,
    Basic,
    Skill,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum DebuffKind {
    Slow,
    BreakImprisonment,
    SkillImprisonment,
    Weightless {
        defense_down_bp: u16,
        resistance_down_bp: u16,
    },
    DefenseDown,
    BalefireBind {
        vulnerability_bp: u16,
    },
    Wilt {
        weaknesses: u8,
    },
    DefenseBug,
    Vulnerability,
    WoesWhisper,
    DotVulnerability,
    UltimateVulnerability,
    EffectResistanceDown,
    Besotted,
    Befog,
    WitheredLeaf,
    SeamStitch,
    Unnerved,
    ThanatoplumRebloom,
    Standoff,
    Taunt,
    AttackDown,
    Weaken,
    Patron,
    AllResistanceDown,
    ResistanceDown(Element),
    Epiphany {
        only_on_turn: bool,
        effect_resistance_down_bp: u16,
    },
    ImplantedWeakness(Element),
    AccumulatedWeakness(Element),
    RestrictedWeakness,
    Sublimation {
        blocks_action: bool,
    },
    Reverberation,
    StrongReverberation,
    Edict(EdictRule),
    PranaSiphon,
    Terrified,
    Fear,
    ThunderwoeMark,
    TeamTargetLock,
    DetonateMark {
        charges: u8,
    },
    SwarmVulnerability {
        per_stack_bp: u32,
        max_stacks: u8,
        stacks: u8,
    },
    DeepFreeze {
        stacks: u8,
        slow_per_stack_bp: u16,
        ice_res_down_per_stack_bp: u16,
        max_stacks: u8,
    },
    AlienDream {
        heal_ratio_bp: u16,
    },
    Outrage,
    Dominated {
        damage_ratio_bp: u32,
    },
    ElationControl {
        sp_chance_bp: u32,
    },
    BeastVenom,
    BeastParalyze,
}

impl DebuffKind {
    pub(in crate::battle) fn is_cleansable_permanent(self) -> bool {
        matches!(self, Self::ThunderwoeMark | Self::DeepFreeze { .. })
    }

    pub(in crate::battle) fn is_control(self) -> bool {
        matches!(
            self,
            Self::BreakImprisonment
                | Self::SkillImprisonment
                | Self::StrongReverberation
                | Self::Fear
                | Self::AlienDream { .. }
                | Self::Outrage
                | Self::Dominated { .. }
                | Self::BeastParalyze
                | Self::Sublimation {
                    blocks_action: true
                }
        )
    }

    pub(in crate::battle) fn is_speed_down(self) -> bool {
        matches!(
            self,
            Self::Slow
                | Self::BreakImprisonment
                | Self::SkillImprisonment
                | Self::Weightless { .. }
                | Self::DeepFreeze { .. }
        )
    }

    fn status(self) -> StatusKind {
        match self {
            Self::Slow | Self::BreakImprisonment => StatusKind::Slow,
            Self::SkillImprisonment => StatusKind::Imprisoned,
            Self::Weightless { .. } => StatusKind::Weightless,
            Self::DefenseDown | Self::DefenseBug => StatusKind::DefenseDown,
            Self::BalefireBind { .. } => StatusKind::BalefireBind,
            Self::Wilt { .. } => StatusKind::Wilt,
            Self::Vulnerability => StatusKind::Vulnerability,
            Self::WoesWhisper => StatusKind::WoesWhisper,
            Self::DotVulnerability => StatusKind::DotVulnerability,
            Self::UltimateVulnerability => StatusKind::UltimateVulnerability,
            Self::EffectResistanceDown => StatusKind::EffectResistanceDown,
            Self::Besotted => StatusKind::Besotted,
            Self::Befog => StatusKind::Befog,
            Self::WitheredLeaf => StatusKind::WitheredLeaf,
            Self::SeamStitch => StatusKind::SeamStitch,
            Self::Unnerved => StatusKind::Unnerved,
            Self::ThanatoplumRebloom => StatusKind::ThanatoplumRebloom,
            Self::Standoff => StatusKind::Standoff,
            Self::Taunt => StatusKind::Taunt,
            Self::AttackDown => StatusKind::AttackDown,
            Self::Weaken => StatusKind::Weaken,
            Self::Patron => StatusKind::Patron,
            Self::AllResistanceDown | Self::ResistanceDown(_) => StatusKind::ResistanceDown,
            Self::Epiphany { .. } => StatusKind::Epiphany,
            Self::ImplantedWeakness(_) | Self::AccumulatedWeakness(_) => {
                StatusKind::WeaknessImplanted
            }
            Self::RestrictedWeakness => StatusKind::RestrictedWeakness,
            Self::Sublimation { .. } => StatusKind::Sublimation,
            Self::Reverberation => StatusKind::Reverberation,
            Self::StrongReverberation => StatusKind::StrongReverberation,
            Self::Edict(_) => StatusKind::Edict,
            Self::PranaSiphon => StatusKind::PranaSiphon,
            Self::Terrified => StatusKind::Terrified,
            Self::Fear => StatusKind::Fear,
            Self::ThunderwoeMark | Self::TeamTargetLock | Self::DetonateMark { .. } => {
                StatusKind::TargetLock
            }
            Self::SwarmVulnerability { .. } => StatusKind::Vulnerability,
            Self::DeepFreeze { .. } => StatusKind::Slow,
            Self::AlienDream { .. } => StatusKind::AlienDream,
            Self::Outrage | Self::Dominated { .. } => StatusKind::Taunt,
            Self::ElationControl { .. } => StatusKind::Edict,
            Self::BeastVenom => StatusKind::Weaken,
            Self::BeastParalyze => StatusKind::Imprisoned,
        }
    }

    pub(in crate::battle) fn grants_weakness(self, element: Element) -> bool {
        match self {
            Self::Sublimation { .. } | Self::RestrictedWeakness => true,
            Self::Wilt { weaknesses } => weaknesses & (1 << element.index()) != 0,
            Self::ImplantedWeakness(weakness) | Self::AccumulatedWeakness(weakness) => {
                weakness == element
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn reduces_defense(self) -> bool {
        matches!(
            self,
            Self::DefenseDown | Self::DefenseBug | Self::Wilt { .. } | Self::BalefireBind { .. }
        )
    }

    pub(in crate::battle) fn reduces_resistance_to(self, element: Element) -> bool {
        match self {
            Self::AllResistanceDown => true,
            Self::ResistanceDown(affected) | Self::ImplantedWeakness(affected) => {
                affected == element
            }
            _ => false,
        }
    }

    pub(in crate::battle) fn is_break_vulnerability(self) -> bool {
        matches!(self, Self::Befog | Self::Besotted | Self::WitheredLeaf)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Debuff {
    pub source: usize,
    pub kind: DebuffKind,
    pub bp: u32,
    expires_after_turn: Option<u32>,
}

impl Debuff {
    pub(in crate::battle) fn remaining_turns(self, turn: u32) -> Option<u32> {
        self.expires_after_turn.map(|end| end.saturating_sub(turn))
    }
}

#[derive(Clone, Copy)]
pub(super) struct HealOverTime {
    source: usize,
    origin: Action,
    pub(super) turns: u32,
}

#[derive(Clone, Copy)]
pub(super) struct BreakDot {
    pub source: usize,
    origin: Action,
    pub element: Element,
    turns: u32,
}

#[derive(Clone, Copy)]
pub(super) struct Entanglement {
    source: usize,
    origin: Action,
    stacks: u16,
    skill_damage_bp: Option<u16>,
}

impl Battle<'_> {
    pub(in crate::battle) fn begin_debuff_action(&mut self) -> Option<Vec<usize>> {
        let collector = self.observes_enemy_debuffs.then(Vec::new);
        std::mem::replace(&mut self.enemy_debuff_targets, collector)
    }

    pub(in crate::battle) fn record_enemy_debuff(&mut self, target: usize) {
        if self.enemies().contains(&target)
            && let Some(targets) = &mut self.enemy_debuff_targets
            && !targets.contains(&target)
        {
            targets.push(target);
        }
    }

    pub(in crate::battle) fn finish_debuff_action(
        &mut self,
        source: usize,
        parent: Option<Vec<usize>>,
    ) {
        let targets = std::mem::replace(&mut self.enemy_debuff_targets, parent);
        if let Some(targets) = targets.filter(|targets| !targets.is_empty()) {
            for owner in self.allies() {
                if self.is_targetable(owner)
                    && let Some(mechanics) = self.mechanics(owner)
                {
                    mechanics.on_enemy_debuffs_applied(self, owner, source, &targets);
                }
            }
        }
    }

    pub(in crate::battle) fn is_crowd_controlled(&self, unit: usize) -> bool {
        self.is_frozen(unit)
            || self.units[unit].entanglement.is_some()
            || self.units[unit]
                .debuffs
                .iter()
                .any(|status| status.kind.is_control())
    }

    pub(in crate::battle) fn apply_debuff(
        &mut self,
        source: usize,
        target: usize,
        kind: DebuffKind,
        bp: u32,
        turns: u32,
    ) -> bool {
        if self.units[target].hp == 0
            || ((kind.is_control() || kind == DebuffKind::Taunt)
                && self.resists_enemy_control(source, target))
            || self.resists_debuff(target)
        {
            return false;
        }
        self.store_debuff(source, target, kind, bp, Some(turns))
    }

    pub(in crate::battle) fn apply_permanent_debuff(
        &mut self,
        source: usize,
        target: usize,
        kind: DebuffKind,
        bp: u32,
    ) {
        self.store_debuff(source, target, kind, bp, None);
    }

    pub(in crate::battle) fn apply_guaranteed_debuff(
        &mut self,
        source: usize,
        target: usize,
        kind: DebuffKind,
        bp: u32,
        turns: u32,
    ) -> bool {
        self.store_debuff(source, target, kind, bp, Some(turns))
    }

    pub(in crate::battle) fn implant_weakness(
        &mut self,
        source: usize,
        target: usize,
        element: Element,
        turns: u32,
    ) {
        self.store_debuff(
            source,
            target,
            DebuffKind::ImplantedWeakness(element),
            0,
            Some(turns),
        );
    }

    fn store_debuff(
        &mut self,
        source: usize,
        target: usize,
        kind: DebuffKind,
        bp: u32,
        turns: Option<u32>,
    ) -> bool {
        if self.immune_to_debuffs(target)
            || (kind.is_control() && self.units[target].enemy_state.control_immune)
        {
            return false;
        }
        let state = &mut self.units[target];
        if state.hp == 0 {
            return false;
        }
        let updated = Debuff {
            source,
            kind,
            bp,
            expires_after_turn: turns.map(|turns| state.normal_turns.saturating_add(turns)),
        };
        if let Some(current) = state.debuffs.iter_mut().find(|status| {
            status.source == source
                && (status.kind == kind
                    || matches!(
                        (status.kind, kind),
                        (
                            DebuffKind::ImplantedWeakness(_),
                            DebuffKind::ImplantedWeakness(_)
                        ) | (DebuffKind::Wilt { .. }, DebuffKind::Wilt { .. })
                            | (DebuffKind::Edict(_), DebuffKind::Edict(_))
                            | (
                                DebuffKind::DetonateMark { .. },
                                DebuffKind::DetonateMark { .. }
                            )
                            | (DebuffKind::DeepFreeze { .. }, DebuffKind::DeepFreeze { .. })
                            | (DebuffKind::AlienDream { .. }, DebuffKind::AlienDream { .. })
                    ))
        }) {
            *current = updated;
        } else {
            state.debuffs.push(updated);
        }
        self.record_enemy_debuff(target);
        if kind.is_control() {
            self.abort_black_tide_revenge_if_triggered(target);
        }
        self.emit(
            EventKind::StatusApplied(kind.status()),
            Some(source),
            Some(target),
        );
        if self.observes_weakness_implants
            && matches!(
                kind,
                DebuffKind::ImplantedWeakness(_)
                    | DebuffKind::AccumulatedWeakness(_)
                    | DebuffKind::RestrictedWeakness
                    | DebuffKind::Wilt { .. }
                    | DebuffKind::Sublimation { .. }
            )
            && self.is_party_unit(source)
            && self.enemies().contains(&target)
        {
            self.notify_weakness_implanted(source, target);
        }
        true
    }

    fn notify_weakness_implanted(&mut self, source: usize, target: usize) {
        if (self.action.is_some() || self.in_follow_up())
            && !self.attack_implants.contains(&(source, target))
        {
            self.attack_implants.push((source, target));
        }
        for owner in self.allies() {
            if self.is_targetable(owner)
                && let Some(rules) = self.mechanics(owner)
                && rules.observes_weakness_implants()
            {
                rules.on_weakness_implanted(self, owner, source);
            }
        }
    }

    pub(in crate::battle) fn apply_break_slow(&mut self, actor: usize, target: usize) -> bool {
        self.apply_debuff(actor, target, DebuffKind::BreakImprisonment, 1_000, 1)
    }

    pub(in crate::battle) fn apply_speed_down(
        &mut self,
        actor: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(actor, target, DebuffKind::Slow, bp, turns);
    }

    pub(in crate::battle) fn apply_skill_imprisonment(
        &mut self,
        source: usize,
        target: usize,
        slow_bp: u32,
        delay_bp: u16,
    ) {
        if self.apply_debuff(source, target, DebuffKind::SkillImprisonment, slow_bp, 1) {
            self.delay_action(source, target, delay_bp);
        }
    }

    pub(in crate::battle) fn has_weightless(&self, source: usize, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            status.source == source && matches!(status.kind, DebuffKind::Weightless { .. })
        })
    }

    pub(in crate::battle) fn is_slowed(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind.is_speed_down())
    }

    pub(in crate::battle) fn has_besotted_from(&self, target: usize, source: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::Besotted && status.source == source)
    }

    pub(in crate::battle) fn attack_down_bp(&self, unit: usize) -> u32 {
        self.units[unit]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::AttackDown)
            .map(|status| status.bp)
            .fold(0, u32::saturating_add)
    }

    pub(in crate::battle) fn apply_defense_down(
        &mut self,
        actor: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(actor, target, DebuffKind::DefenseDown, bp, turns);
    }

    pub(in crate::battle) fn apply_vulnerability(
        &mut self,
        actor: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(actor, target, DebuffKind::Vulnerability, bp, turns);
    }

    pub(in crate::battle) fn vulnerability_from(&self, source: usize, target: usize) -> u32 {
        self.units[target]
            .debuffs
            .iter()
            .find(|debuff| debuff.kind == DebuffKind::Vulnerability && debuff.source == source)
            .map_or(0, |debuff| debuff.bp)
    }

    pub(in crate::battle) fn apply_effect_resistance_down(
        &mut self,
        actor: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(actor, target, DebuffKind::EffectResistanceDown, bp, turns);
    }

    pub(in crate::battle) fn apply_dot_vulnerability(
        &mut self,
        actor: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(actor, target, DebuffKind::DotVulnerability, bp, turns);
    }

    pub(in crate::battle) fn apply_resistance_down(
        &mut self,
        actor: usize,
        target: usize,
        element: Element,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(
            actor,
            target,
            DebuffKind::ResistanceDown(element),
            bp,
            turns,
        );
    }

    pub(in crate::battle) fn is_debuffed(&self, target: usize) -> bool {
        self.debuff_count(target) > 0
    }

    pub(in crate::battle) fn has_epiphany_from(&self, source: usize, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            status.source == source && matches!(status.kind, DebuffKind::Epiphany { .. })
        })
    }

    pub(in crate::battle) fn debuff_count(&self, target: usize) -> usize {
        let state = &self.units[target];
        let special = self
            .allies()
            .filter(|&owner| self.units[owner].hp > 0)
            .filter_map(|owner| self.mechanics(owner).map(|rules| (owner, rules)))
            .map(|(owner, rules)| rules.additional_debuff_count(self, owner, target))
            .sum::<usize>();
        state
            .debuffs
            .iter()
            .filter(|status| !matches!(status.kind, DebuffKind::TeamTargetLock))
            .count()
            + usize::from(state.magnitude(StatusKind::Vulnerability) > 0)
            + usize::from(self.is_frozen(target))
            + state.shocks.len()
            + usize::from(state.entanglement.is_some())
            + state.break_dots.len()
            + usize::from(state.black_swan.arcana.is_some())
            + self.standalone_skill_dot_count(target)
            + special
    }

    pub(in crate::battle) fn cleanse_crowd_control(&mut self, actor: usize, target: usize) {
        let mut cleared = self.clear_freeze(target);
        if let Some(status) = self.units[target].entanglement.take() {
            cleared = true;
            self.emit(
                EventKind::StatusExpired(StatusKind::Entangled),
                Some(status.source),
                Some(target),
            );
        }
        let control = self.units[target]
            .debuffs
            .extract_if(.., |debuff| debuff.kind.is_control())
            .collect::<Vec<_>>();
        for debuff in control {
            cleared = true;
            self.emit(
                EventKind::StatusExpired(debuff.kind.status()),
                Some(debuff.source),
                Some(target),
            );
        }
        if cleared {
            self.emit(EventKind::StatusCleared, Some(actor), Some(target));
        }
    }

    pub(in crate::battle) fn cleanse_one(&mut self, actor: usize, target: usize) -> bool {
        let state = &mut self.units[target];
        let expired = if let Some(index) = state.debuffs.iter().position(|status| {
            status.expires_after_turn.is_some() || status.kind.is_cleansable_permanent()
        }) {
            let status = state.debuffs.remove(index);
            Some((status.kind.status(), status.source))
        } else {
            state.statuses[StatusKind::Vulnerability.index()]
                .take()
                .map(|status| (StatusKind::Vulnerability, status.source))
        };
        if let Some((kind, source)) = expired {
            self.emit(EventKind::StatusExpired(kind), Some(source), Some(target));
        } else if !self.clear_freeze(target)
            && !self.clear_shock(target)
            && !self.clear_periodic_debuff(target)
        {
            let Some(status) = self.units[target].entanglement.take() else {
                return false;
            };
            self.emit(
                EventKind::StatusExpired(StatusKind::Entangled),
                Some(status.source),
                Some(target),
            );
        }
        self.emit(EventKind::StatusCleared, Some(actor), Some(target));
        if self.is_party_unit(target) {
            self.check_enemy_dot_charge_monitors();
        }
        true
    }

    pub(in crate::battle) fn cleanse_control(&mut self, actor: usize, target: usize) {
        let expired: Vec<_> = self.units[target]
            .debuffs
            .extract_if(.., |status| status.kind.is_control())
            .collect();
        let mut cleared = self.clear_freeze(target) || !expired.is_empty();
        for status in expired {
            self.emit(
                EventKind::StatusExpired(status.kind.status()),
                Some(status.source),
                Some(target),
            );
        }
        if let Some(status) = self.units[target].entanglement.take() {
            cleared = true;
            self.emit(
                EventKind::StatusExpired(StatusKind::Entangled),
                Some(status.source),
                Some(target),
            );
        }
        if cleared {
            self.emit(EventKind::StatusCleared, Some(actor), Some(target));
        }
    }

    fn clear_periodic_debuff(&mut self, target: usize) -> bool {
        let state = &mut self.units[target];
        if !state.skill_dots.is_empty() {
            state.skill_dots.remove(0);
        } else if !state.break_dots.is_empty() {
            state.break_dots.remove(0);
        } else if let Some(arcana) = state.black_swan.arcana.take() {
            self.emit(
                EventKind::StatusExpired(StatusKind::Arcana),
                Some(arcana.source),
                Some(target),
            );
        } else {
            return false;
        }
        true
    }

    pub(in crate::battle) fn dispel_one(&mut self, actor: usize, target: usize) -> bool {
        let state = &mut self.units[target];
        for kind in [StatusKind::Shield, StatusKind::SpeedUp] {
            if let Some(status) = state.statuses[kind.index()].take() {
                self.emit(
                    EventKind::StatusExpired(kind),
                    Some(status.source),
                    Some(target),
                );
                self.emit(EventKind::StatusCleared, Some(actor), Some(target));
                return true;
            }
        }
        if let Some(buff) = self.units[target].enemy_state.dispellable_buffs.pop() {
            let expired_kind = match buff {
                super::enemy::EnemyBuffKind::RebirthAccelerate { .. }
                | super::enemy::EnemyBuffKind::RockRebelSpeed { .. } => StatusKind::SpeedUp,
                super::enemy::EnemyBuffKind::VagrantInspire { .. }
                | super::enemy::EnemyBuffKind::MaskFocusAttack { .. }
                | super::enemy::EnemyBuffKind::Rebirth
                | super::enemy::EnemyBuffKind::ValkyrieWrath
                | super::enemy::EnemyBuffKind::ScholarPreach { .. }
                | super::enemy::EnemyBuffKind::FastAction
                | super::enemy::EnemyBuffKind::ZandarPotentialRealized { .. }
                | super::enemy::EnemyBuffKind::ZandarPermanentFastAction => {
                    StatusKind::EnemyEnhanced
                }
            };
            self.emit(
                EventKind::StatusExpired(expired_kind),
                Some(target),
                Some(target),
            );
            self.emit(EventKind::StatusCleared, Some(actor), Some(target));
            if matches!(buff, super::enemy::EnemyBuffKind::Rebirth) {
                self.refresh_shape_shifter_draining_hit();
            }
            return true;
        }
        let undispellable_enhanced = matches!(
            &self.plan.units[target].kit,
            super::Kit::OfficialEnemy(kit)
                if matches!(
                    kit.passive,
                    super::enemy::EnemyPassiveKind::SamSecondaryCombustion { .. }
                )
        );
        if !undispellable_enhanced && self.units[target].enemy_state.enhanced_damage_bonus_bp > 0 {
            self.units[target].enemy_state.enhanced_damage_bonus_bp = 0;
            self.units[target].enemy_state.enhanced_state = false;
            self.emit(
                EventKind::StatusExpired(StatusKind::EnemyEnhanced),
                Some(target),
                Some(target),
            );
            self.emit(EventKind::StatusCleared, Some(actor), Some(target));
            return true;
        }
        false
    }
}
