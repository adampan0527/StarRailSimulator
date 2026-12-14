//! Endgame stage buffs (Apocalyptic Shadow axiom and selectable node buffs).

use crate::{Action, DamageKind};

use super::{Battle, resolve::DamageEvent, support::OffenseBuffs, support::OffenseContext};

/// Apocalyptic Shadow 3022/3023 axiom: Skill vulnerability +25%, Elation vulnerability +15%.
pub const AS_RUINOUS_EMBERS_ID: u32 = 3_110_018;
/// Node 1 buff: 1/2/3/4 Elation allies -> team Elation +10%/20%/30%/60%.
pub const AS_MAGIC_TIME_ID: u32 = 3_111_094;
/// Node 1 buff: Slot 1 ally Elation Skill -> +20% Merrymake and +10 Punchline.
pub const AS_MONEY_EMPIRE_ID: u32 = 3_111_095;
/// Node 1 buff: Team Skill/Ultimate DMG +50%, Ultimate grants +10 Punchline.
pub const AS_FALL_OF_DEMON_CASTLE_ID: u32 = 3_111_096;
/// Node 2 buff: Memosprite damage ignores 20% DEF.
pub const AS_UNSTOPPABLE_ID: u32 = 3_111_065;
/// Node 2 buff: Team Skill DMG +30%.
pub const AS_VITALITY_SURGE_ID: u32 = 3_111_066;

impl Battle<'_> {
    pub(super) fn has_stage_buff(&self, id: u32) -> bool {
        self.plan.stage_buff_ids.contains(&id)
    }

    pub(super) fn add_stage_offense_buffs(
        &self,
        total: &mut OffenseBuffs,
        context: OffenseContext,
    ) {
        if self.plan.stage_buff_ids.is_empty() {
            return;
        }
        if self.has_stage_buff(AS_MAGIC_TIME_ID) {
            let bonus = match self.elation_team_size() {
                0 => 0,
                1 => 1_000,
                2 => 2_000,
                3 => 3_000,
                _ => 6_000,
            };
            total.elation_bp = total.elation_bp.saturating_add(bonus);
        }
        if self.has_stage_buff(AS_MONEY_EMPIRE_ID)
            && context.actor == 0
            && context.kind == DamageKind::Elation
        {
            total.merrymake_bp = total.merrymake_bp.saturating_add(2_000);
        }
        if self.has_stage_buff(AS_FALL_OF_DEMON_CASTLE_ID)
            && (context.direct_skill || context.ultimate)
        {
            total.damage_bp = total.damage_bp.saturating_add(5_000);
        }
        if self.has_stage_buff(AS_VITALITY_SURGE_ID) && context.direct_skill {
            total.damage_bp = total.damage_bp.saturating_add(3_000);
        }
        if self.has_stage_buff(AS_UNSTOPPABLE_ID) && context.summon {
            total.defense_ignore_bp = total.defense_ignore_bp.saturating_add(2_000);
        }
    }

    pub(super) fn stage_target_vulnerability_bp(&self, target: usize, event: &DamageEvent) -> u32 {
        if self.plan.stage_buff_ids.is_empty() || self.is_party_unit(target) {
            return 0;
        }
        let mut vuln = 0_u32;
        if self.has_stage_buff(AS_RUINOUS_EMBERS_ID) {
            if event.kind == DamageKind::Elation {
                vuln = vuln.saturating_add(1_500);
            } else if event.kind == DamageKind::Direct
                && matches!(event.origin, Some(Action::Skill | Action::EnhancedSkill))
            {
                vuln = vuln.saturating_add(2_500);
            }
        }
        vuln
    }

    pub(super) fn on_stage_buff_ally_action(&mut self, actor: usize, action: Action) {
        if self.plan.stage_buff_ids.is_empty() {
            return;
        }
        if self.has_stage_buff(AS_MONEY_EMPIRE_ID) && actor == 0 && action == Action::ElationSkill {
            self.add_punchline(actor, 10);
        }
        if self.has_stage_buff(AS_FALL_OF_DEMON_CASTLE_ID) && action.is_ultimate() {
            self.add_punchline(actor, 10);
        }
    }
}
