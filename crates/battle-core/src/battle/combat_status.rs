use crate::{Action, DamageKind, EventKind, StatusKind, fixture::Element};

use super::{Battle, resolve::gauge_for};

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
    pub(super) fn is_cleansable_permanent(self) -> bool {
        matches!(self, Self::ThunderwoeMark | Self::DeepFreeze { .. })
    }

    pub(super) fn is_control(self) -> bool {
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

    pub(super) fn is_speed_down(self) -> bool {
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

    pub(super) fn grants_weakness(self, element: Element) -> bool {
        match self {
            Self::Sublimation { .. } | Self::RestrictedWeakness => true,
            Self::Wilt { weaknesses } => weaknesses & (1 << element.index()) != 0,
            Self::ImplantedWeakness(weakness) | Self::AccumulatedWeakness(weakness) => {
                weakness == element
            }
            _ => false,
        }
    }

    pub(super) fn reduces_defense(self) -> bool {
        matches!(
            self,
            Self::DefenseDown | Self::DefenseBug | Self::Wilt { .. } | Self::BalefireBind { .. }
        )
    }

    pub(super) fn reduces_resistance_to(self, element: Element) -> bool {
        match self {
            Self::AllResistanceDown => true,
            Self::ResistanceDown(affected) | Self::ImplantedWeakness(affected) => {
                affected == element
            }
            _ => false,
        }
    }

    pub(super) fn is_break_vulnerability(self) -> bool {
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
    pub(super) fn remaining_turns(self, turn: u32) -> Option<u32> {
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
    pub(super) fn begin_debuff_action(&mut self) -> Option<Vec<usize>> {
        let collector = self.observes_enemy_debuffs.then(Vec::new);
        std::mem::replace(&mut self.enemy_debuff_targets, collector)
    }

    pub(super) fn record_enemy_debuff(&mut self, target: usize) {
        if self.enemies().contains(&target)
            && let Some(targets) = &mut self.enemy_debuff_targets
            && !targets.contains(&target)
        {
            targets.push(target);
        }
    }

    pub(super) fn finish_debuff_action(&mut self, source: usize, parent: Option<Vec<usize>>) {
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

    pub(super) fn is_crowd_controlled(&self, unit: usize) -> bool {
        self.is_frozen(unit)
            || self.units[unit].entanglement.is_some()
            || self.units[unit]
                .debuffs
                .iter()
                .any(|status| status.kind.is_control())
    }

    pub(super) fn apply_debuff(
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

    pub(super) fn apply_permanent_debuff(
        &mut self,
        source: usize,
        target: usize,
        kind: DebuffKind,
        bp: u32,
    ) {
        self.store_debuff(source, target, kind, bp, None);
    }

    pub(super) fn apply_guaranteed_debuff(
        &mut self,
        source: usize,
        target: usize,
        kind: DebuffKind,
        bp: u32,
        turns: u32,
    ) -> bool {
        self.store_debuff(source, target, kind, bp, Some(turns))
    }

    pub(super) fn implant_weakness(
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

    pub(super) fn apply_break_slow(&mut self, actor: usize, target: usize) -> bool {
        self.apply_debuff(actor, target, DebuffKind::BreakImprisonment, 1_000, 1)
    }

    pub(super) fn apply_speed_down(&mut self, actor: usize, target: usize, bp: u32, turns: u32) {
        self.apply_debuff(actor, target, DebuffKind::Slow, bp, turns);
    }

    pub(super) fn apply_skill_imprisonment(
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

    pub(super) fn has_weightless(&self, source: usize, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            status.source == source && matches!(status.kind, DebuffKind::Weightless { .. })
        })
    }

    pub(super) fn is_slowed(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind.is_speed_down())
    }

    pub(super) fn has_besotted_from(&self, target: usize, source: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::Besotted && status.source == source)
    }

    pub(super) fn attack_down_bp(&self, unit: usize) -> u32 {
        self.units[unit]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::AttackDown)
            .map(|status| status.bp)
            .fold(0, u32::saturating_add)
    }

    pub(super) fn apply_defense_down(&mut self, actor: usize, target: usize, bp: u32, turns: u32) {
        self.apply_debuff(actor, target, DebuffKind::DefenseDown, bp, turns);
    }

    pub(super) fn apply_vulnerability(&mut self, actor: usize, target: usize, bp: u32, turns: u32) {
        self.apply_debuff(actor, target, DebuffKind::Vulnerability, bp, turns);
    }

    pub(super) fn vulnerability_from(&self, source: usize, target: usize) -> u32 {
        self.units[target]
            .debuffs
            .iter()
            .find(|debuff| debuff.kind == DebuffKind::Vulnerability && debuff.source == source)
            .map_or(0, |debuff| debuff.bp)
    }

    pub(super) fn apply_effect_resistance_down(
        &mut self,
        actor: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(actor, target, DebuffKind::EffectResistanceDown, bp, turns);
    }

    pub(super) fn apply_dot_vulnerability(
        &mut self,
        actor: usize,
        target: usize,
        bp: u32,
        turns: u32,
    ) {
        self.apply_debuff(actor, target, DebuffKind::DotVulnerability, bp, turns);
    }

    pub(super) fn apply_resistance_down(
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

    pub(super) fn is_debuffed(&self, target: usize) -> bool {
        self.debuff_count(target) > 0
    }

    pub(super) fn has_epiphany_from(&self, source: usize, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            status.source == source && matches!(status.kind, DebuffKind::Epiphany { .. })
        })
    }

    pub(super) fn debuff_count(&self, target: usize) -> usize {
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

    pub(super) fn cleanse_crowd_control(&mut self, actor: usize, target: usize) {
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

    pub(super) fn cleanse_one(&mut self, actor: usize, target: usize) -> bool {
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

    pub(super) fn cleanse_control(&mut self, actor: usize, target: usize) {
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

    pub(super) fn dispel_one(&mut self, actor: usize, target: usize) -> bool {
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

    pub(super) fn taunted_enemy_source(&self, unit: usize) -> Option<usize> {
        let enemies = self.enemies();
        self.units[unit].debuffs.iter().find_map(|status| {
            (status.kind == DebuffKind::Taunt
                && enemies.contains(&status.source)
                && self.is_targetable(status.source))
            .then_some(status.source)
        })
    }

    pub(super) fn clear_taunt_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            self.remove_debuff(source, target, DebuffKind::Taunt);
        }
    }

    pub(super) fn has_thunderwoe_mark(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::ThunderwoeMark)
    }

    pub(super) fn has_thunderwoe_mark_from(&self, source: usize, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.source == source && status.kind == DebuffKind::ThunderwoeMark)
    }

    pub(super) fn apply_thunderwoe_mark(&mut self, source: usize, target: usize) -> bool {
        self.store_debuff(source, target, DebuffKind::ThunderwoeMark, 0, None)
    }

    pub(super) fn clear_thunderwoe_marks_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            self.remove_debuff(source, target, DebuffKind::ThunderwoeMark);
        }
    }

    pub(super) fn apply_team_target_lock(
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

    pub(super) fn clear_team_target_lock_from(&mut self, source: usize, target: Option<usize>) {
        let targets: Vec<_> = match target {
            Some(unit) => vec![unit],
            None => self.party_units().collect(),
        };
        for unit in targets {
            self.remove_debuff(source, unit, DebuffKind::TeamTargetLock);
        }
    }

    pub(super) fn team_locked_ally(&self) -> Option<usize> {
        self.party_units().find(|&unit| {
            self.can_enemy_target(unit)
                && self.units[unit]
                    .debuffs
                    .iter()
                    .any(|status| status.kind == DebuffKind::TeamTargetLock)
        })
    }

    pub(super) fn apply_detonate_mark(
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

    pub(super) fn has_outrage(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::Outrage)
    }

    pub(super) fn dominated_info(&self, target: usize) -> Option<(usize, u32)> {
        self.units[target].debuffs.iter().find_map(|status| {
            if let DebuffKind::Dominated { damage_ratio_bp } = status.kind {
                Some((status.source, damage_ratio_bp))
            } else {
                None
            }
        })
    }

    pub(super) fn apply_swarm_vulnerability(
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

    pub(super) fn has_entanglement(&self, target: usize) -> bool {
        self.units[target].entanglement.is_some()
    }
    pub(super) fn expire_sublimation(&mut self, target: usize) -> bool {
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

    pub(super) fn consume_strong_reverberation(&mut self, target: usize) -> bool {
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

    pub(super) fn trigger_reverberation_on_hit(&mut self, source: usize, target: usize) -> bool {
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

    pub(super) fn has_strong_reverberation(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::StrongReverberation)
    }

    pub(super) fn has_reverberation_or_strong(&self, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            matches!(
                status.kind,
                DebuffKind::Reverberation | DebuffKind::StrongReverberation
            )
        })
    }

    pub(super) fn clear_strong_reverberation(&mut self, target: usize) {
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

    pub(super) fn has_skill_imprisonment_from(&self, source: usize, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.source == source && status.kind == DebuffKind::SkillImprisonment)
    }

    pub(super) fn has_any_imprisonment(&self, target: usize) -> bool {
        self.units[target].debuffs.iter().any(|status| {
            matches!(
                status.kind,
                DebuffKind::SkillImprisonment | DebuffKind::BreakImprisonment
            )
        })
    }

    pub(super) fn apply_deep_freeze(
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

    pub(super) fn apply_alien_dream(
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

    pub(super) fn has_alien_dream(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| matches!(status.kind, DebuffKind::AlienDream { .. }))
    }

    pub(super) fn wake_alien_dream(&mut self, target: usize) {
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

    pub(super) fn process_ally_alien_dream_turn_start(&mut self, target: usize) -> bool {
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
            let heal = super::support::percentage_of(
                self.effective_max_hp(target),
                u32::from(heal_ratio_bp),
            );
            self.heal_unit(target, target, heal);
        }
        self.reset_gauge(target);
        true
    }

    pub(super) fn apply_edict(
        &mut self,
        source: usize,
        target: usize,
        rule: EdictRule,
        turns: u32,
    ) -> bool {
        self.store_debuff(source, target, DebuffKind::Edict(rule), 0, Some(turns))
    }

    pub(super) fn clear_edicts_from(&mut self, source: usize) {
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

    pub(super) fn has_active_edict_from(&self, source: usize) -> bool {
        self.party_units().any(|unit| {
            self.units[unit].hp > 0
                && self.units[unit].debuffs.iter().any(|status| {
                    status.source == source && matches!(status.kind, DebuffKind::Edict(_))
                })
        })
    }

    pub(super) fn consume_edict(&mut self, target: usize, source: usize, rule: EdictRule) -> bool {
        let has = self.units[target]
            .debuffs
            .iter()
            .any(|status| status.source == source && status.kind == DebuffKind::Edict(rule));
        if has {
            self.remove_debuff(source, target, DebuffKind::Edict(rule));
        }
        has
    }

    pub(super) fn active_edict_sources(&self, target: usize, rule: EdictRule) -> Vec<usize> {
        self.units[target]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::Edict(rule))
            .map(|status| status.source)
            .collect()
    }

    pub(super) fn apply_prana_siphon(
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

    pub(super) fn prana_siphon_reduction_bp(&self, target: usize) -> u32 {
        self.units[target]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::PranaSiphon)
            .map(|status| status.bp)
            .fold(0, u32::saturating_add)
    }

    pub(super) fn apply_terrified(&mut self, source: usize, target: usize) -> bool {
        if self.has_terrified_or_fear(target) {
            return false;
        }
        self.store_debuff(source, target, DebuffKind::Terrified, 2, None)
    }

    pub(super) fn clear_terrified_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            self.remove_debuff(source, target, DebuffKind::Terrified);
        }
    }

    pub(super) fn cleanse_terrified_on_attack(&mut self, attacker: usize, attacked: &[usize]) {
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

    pub(super) fn has_terrified_or_fear(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| matches!(status.kind, DebuffKind::Terrified | DebuffKind::Fear))
    }

    pub(super) fn process_ally_fear_turn_start(&mut self, target: usize) -> bool {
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

    pub(super) fn expire_debuffs(&mut self, target: usize) {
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

    pub(super) fn remove_debuff(&mut self, source: usize, target: usize, kind: DebuffKind) {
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

    pub(super) fn apply_heal_over_time(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
        origin: Action,
    ) {
        self.refresh_heal_over_time(source, target, turns, origin, false);
    }

    pub(super) fn apply_shared_heal_over_time(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
        origin: Action,
    ) {
        self.refresh_heal_over_time(source, target, turns, origin, true);
    }

    fn refresh_heal_over_time(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
        origin: Action,
        shared: bool,
    ) {
        if !self.is_targetable(target) {
            return;
        }
        let heals = &mut self.units[target].heals_over_time;
        let status = HealOverTime {
            source,
            origin,
            turns,
        };
        if let Some(existing) = heals
            .iter_mut()
            .find(|heal| heal.source == source && (shared || heal.origin == origin))
        {
            *existing = status;
        } else if turns > 0 {
            heals.push(status);
        }
    }

    pub(super) fn tick_heals_over_time(&mut self, target: usize) {
        let heals = self.units[target].heals_over_time.clone();
        for heal in heals {
            if let Some(mechanics) = self.mechanics(heal.source) {
                mechanics.heal_over_time(self, heal.source, target, heal.origin);
            }
        }
        let heals = &mut self.units[target].heals_over_time;
        for heal in heals.iter_mut() {
            heal.turns = heal.turns.saturating_sub(1);
        }
        heals.retain(|heal| heal.turns > 0);
    }

    pub(super) fn apply_break_dot(
        &mut self,
        source: usize,
        target: usize,
        element: Element,
        origin: Action,
    ) {
        if self.resists_debuff(target) {
            return;
        }
        let status = BreakDot {
            source,
            origin,
            element,
            turns: 2,
        };
        let dots = &mut self.units[target].break_dots;
        if let Some(dot) = dots.iter_mut().find(|dot| dot.element == element) {
            *dot = status;
        } else {
            dots.push(status);
        }
        self.record_enemy_debuff(target);
    }

    pub(super) fn tick_break_dots(&mut self, target: usize) {
        let dots = self.units[target].break_dots.clone();
        for dot in dots {
            if self.units[target].hp == 0 {
                return;
            }
            self.break_status_hit(
                dot.source,
                target,
                dot.element,
                dot.origin,
                DamageKind::DamageOverTime,
            );
        }
        self.units[target].break_dots.retain_mut(|dot| {
            dot.turns = dot.turns.saturating_sub(1);
            dot.turns > 0
        });
    }

    pub(super) fn apply_entanglement(
        &mut self,
        source: usize,
        target: usize,
        origin: Action,
        break_effect_bp: u32,
    ) {
        if self.resists_enemy_control(source, target) || self.resists_debuff(target) {
            return;
        }
        self.units[target].entanglement = Some(Entanglement {
            source,
            origin,
            stacks: 1,
            skill_damage_bp: None,
        });
        self.abort_black_tide_revenge_if_triggered(target);
        self.record_enemy_debuff(target);
        self.emit(
            EventKind::StatusApplied(StatusKind::Entangled),
            Some(source),
            Some(target),
        );
        let delay = gauge_for(2_000) / 10_000 * (10_000 + u64::from(break_effect_bp));
        self.shift_gauge(
            source,
            target,
            self.units[target].gauge_quanta + delay,
            false,
        );
    }

    pub(super) fn apply_enemy_entanglement(
        &mut self,
        source: usize,
        target: usize,
        delay_bp: u16,
        damage_multiplier_bp: u16,
    ) {
        if self.resists_enemy_control(source, target) || self.resists_debuff(target) {
            return;
        }
        self.units[target].entanglement = Some(Entanglement {
            source,
            origin: Action::Basic,
            stacks: 1,
            skill_damage_bp: Some(damage_multiplier_bp),
        });
        self.record_enemy_debuff(target);
        self.emit(
            EventKind::StatusApplied(StatusKind::Entangled),
            Some(source),
            Some(target),
        );
        self.delay_action(source, target, delay_bp);
    }

    pub(super) fn stack_entanglement(&mut self, target: usize) {
        if let Some(status) = &mut self.units[target].entanglement {
            status.stacks = (status.stacks + 1).min(5);
        }
    }

    pub(super) fn tick_entanglement(&mut self, target: usize) {
        let Some(status) = self.units[target].entanglement.take() else {
            return;
        };
        if let Some(multiplier_bp) = status.skill_damage_bp {
            self.secondary_hit(
                status.source,
                target,
                Element::Quantum,
                multiplier_bp.saturating_mul(status.stacks),
                DamageKind::Additional,
                status.origin,
            );
        } else {
            self.break_status_hit_scaled(
                status.source,
                target,
                Element::Quantum,
                status.origin,
                DamageKind::Additional,
                6_000 * status.stacks,
            );
        }
        self.emit(
            EventKind::StatusExpired(StatusKind::Entangled),
            Some(status.source),
            Some(target),
        );
    }

    pub(super) fn apply_elation_control(
        &mut self,
        source: usize,
        target: usize,
        sp_chance_bp: u32,
    ) -> bool {
        // Replace any existing ElationControl on target (single active instance).
        let existing: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter_map(|status| match status.kind {
                DebuffKind::ElationControl { sp_chance_bp } => Some((status.source, sp_chance_bp)),
                _ => None,
            })
            .collect();
        for (old_source, old_chance) in existing {
            self.remove_debuff(
                old_source,
                target,
                DebuffKind::ElationControl {
                    sp_chance_bp: old_chance,
                },
            );
        }
        self.store_debuff(
            source,
            target,
            DebuffKind::ElationControl { sp_chance_bp },
            0,
            None,
        )
    }

    pub(super) fn has_elation_control(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| matches!(status.kind, DebuffKind::ElationControl { .. }))
    }

    pub(super) fn remove_elation_control(&mut self, target: usize) -> bool {
        let matches: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter_map(|status| match status.kind {
                DebuffKind::ElationControl { sp_chance_bp } => Some((status.source, sp_chance_bp)),
                _ => None,
            })
            .collect();
        if matches.is_empty() {
            return false;
        }
        for (source, sp_chance_bp) in matches {
            self.remove_debuff(source, target, DebuffKind::ElationControl { sp_chance_bp });
        }
        true
    }

    pub(super) fn clear_elation_control_from(&mut self, source: usize) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            let matches: Vec<_> = self.units[target]
                .debuffs
                .iter()
                .filter_map(|status| match status.kind {
                    DebuffKind::ElationControl { sp_chance_bp } if status.source == source => {
                        Some(sp_chance_bp)
                    }
                    _ => None,
                })
                .collect();
            for sp_chance_bp in matches {
                self.remove_debuff(source, target, DebuffKind::ElationControl { sp_chance_bp });
            }
        }
    }

    pub(super) fn trigger_elation_control_on_basic(&mut self, actor: usize) {
        let matches: Vec<_> = self.units[actor]
            .debuffs
            .iter()
            .filter_map(|status| match status.kind {
                DebuffKind::ElationControl { sp_chance_bp } => Some((status.source, sp_chance_bp)),
                _ => None,
            })
            .collect();
        for (source, sp_chance_bp) in matches {
            if sp_chance_bp >= 10_000 || self.rng.below(10_000) < u64::from(sp_chance_bp) {
                self.restore_skill_points(actor, 1);
            }
            self.remove_debuff(source, actor, DebuffKind::ElationControl { sp_chance_bp });
        }
    }

    pub(super) fn apply_beast_venom(
        &mut self,
        source: usize,
        target: usize,
        fatigue_bp: u32,
        turns: u32,
    ) -> bool {
        self.apply_debuff(source, target, DebuffKind::BeastVenom, fatigue_bp, turns)
    }

    pub(super) fn has_beast_venom(&self, target: usize) -> bool {
        self.units[target]
            .debuffs
            .iter()
            .any(|status| status.kind == DebuffKind::BeastVenom)
    }

    pub(super) fn remove_beast_venom(&mut self, target: usize) -> bool {
        let sources: Vec<_> = self.units[target]
            .debuffs
            .iter()
            .filter(|status| status.kind == DebuffKind::BeastVenom)
            .map(|status| status.source)
            .collect();
        if sources.is_empty() {
            return false;
        }
        for source in sources {
            self.remove_debuff(source, target, DebuffKind::BeastVenom);
        }
        true
    }

    pub(super) fn clear_beast_venom_from(&mut self, source: usize, advance_action: bool) {
        let targets: Vec<_> = self.party_units().collect();
        for target in targets {
            let has_from = self.units[target]
                .debuffs
                .iter()
                .any(|status| status.kind == DebuffKind::BeastVenom && status.source == source);
            if has_from {
                self.remove_debuff(source, target, DebuffKind::BeastVenom);
                if advance_action && self.units[target].hp > 0 {
                    self.advance(target, 10_000);
                }
            }
        }
    }

    pub(super) fn cleanse_beast_venom_on_elation(&mut self, actor: usize) {
        if self.remove_beast_venom(actor) && self.units[actor].hp > 0 {
            self.advance(actor, 10_000);
        }
    }

    pub(super) fn apply_beast_paralyze(
        &mut self,
        source: usize,
        target: usize,
        turns: u32,
    ) -> bool {
        self.apply_debuff(source, target, DebuffKind::BeastParalyze, 0, turns)
    }

    pub(super) fn consume_beast_paralyze(&mut self, target: usize) -> bool {
        let Some(source) = self.units[target]
            .debuffs
            .iter()
            .find(|status| status.kind == DebuffKind::BeastParalyze)
            .map(|status| status.source)
        else {
            return false;
        };
        self.remove_debuff(source, target, DebuffKind::BeastParalyze);
        true
    }

    pub(super) fn is_ultimate_disabled_by_debuff(&self, actor: usize) -> bool {
        self.units[actor].debuffs.iter().any(|status| {
            matches!(
                status.kind,
                DebuffKind::BeastVenom | DebuffKind::BeastParalyze
            )
        })
    }
}
