//! Apocalyptic Shadow bosses (Immortal, Hoolay, Feixiao, Instigator) skill resolution.

use crate::battle::{
    Battle,
    enemy::{EnemyDebuffKind, EnemyOnHit, EnemyTurnFlow, OfficialEnemyKit},
    support::percentage_of,
};

use super::Skill;

impl Battle<'_> {
    pub(in crate::battle::enemy::apocalyptic_shadow) fn resolve_as_bosses_b_skill(
        &mut self,
        actor: usize,
        _kit: &OfficialEnemyKit,
        skill: Skill,
    ) -> EnemyTurnFlow {
        match skill {
            Skill::ImmortalRejuvenate { .. }
            | Skill::HoolaySoloDuel { .. }
            | Skill::FeixiaoSingleStrike { .. }
            | Skill::FeixiaoEnhanceResonate { .. }
            | Skill::FeixiaoChargeAllParts { .. }
            | Skill::FeixiaoTempestUltimate { .. } => {
                self.resolve_as_bosses_b_skill_part1(actor, skill)
            }
            Skill::FeixiaoWolfCurse { .. }
            | Skill::InstigatorSingleDelayTrigger { .. }
            | Skill::InstigatorFormShiftAoe { .. }
            | Skill::InstigatorSummonLotuses { .. }
            | Skill::InstigatorPhase2AllDelayTrigger { .. }
            | Skill::InstigatorLockAllies => self.resolve_as_bosses_b_skill_part2(actor, skill),
            Skill::InstigatorCalamityUltimate { .. } => {
                self.resolve_as_bosses_b_skill_part3(actor, skill)
            }
        }
    }

    fn resolve_as_bosses_b_skill_part1(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::ImmortalRejuvenate {
                heal_boss_max_hp_bp,
            } => {
                self.notify_active_ability(actor);
                let heal_amount =
                    percentage_of(self.effective_max_hp(actor), heal_boss_max_hp_bp).max(1);
                let summons: Vec<_> = self
                    .enemies()
                    .filter(|&unit| unit != actor && self.units[unit].hp > 0)
                    .collect();
                for summon in summons {
                    self.heal_unit(actor, summon, heal_amount);
                }
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::HoolaySoloDuel {
                element,
                multiplier_bp,
            } => {
                self.as_hoolay_enter_solo_duel(actor, element, multiplier_bp);
                self.finish_enemy_action();
                EnemyTurnFlow::Continue
            }
            Skill::FeixiaoSingleStrike {
                element,
                multiplier_bp,
                sp_hit_milli,
                weaken_chance_bp,
                weaken_bp,
                weaken_turns,
            } => {
                let on_hit = if weaken_chance_bp > 0 && weaken_bp > 0 && weaken_turns > 0 {
                    Some(EnemyOnHit::Debuff {
                        kind: EnemyDebuffKind::Weaken,
                        base_chance_bp: weaken_chance_bp,
                        magnitude_bp: weaken_bp,
                        turns: weaken_turns,
                    })
                } else {
                    None
                };
                if let Some(target) = self.select_official_enemy_target(actor) {
                    self.resolve_official_enemy_single_hit(
                        actor,
                        target,
                        element,
                        multiplier_bp,
                        sp_hit_milli,
                        on_hit,
                    );
                }
                self.units[actor].enemy_state.extra_action_enabled = false;
                EnemyTurnFlow::Continue
            }
            Skill::FeixiaoEnhanceResonate { delay_ratio_bp } => {
                self.as_feixiao_enhance_resonate(actor, delay_ratio_bp);
                EnemyTurnFlow::Continue
            }
            Skill::FeixiaoChargeAllParts { delay_ratio_bp } => {
                self.as_feixiao_charge_all_parts(actor, delay_ratio_bp);
                EnemyTurnFlow::Continue
            }
            Skill::FeixiaoTempestUltimate {
                element,
                base_multiplier_bp,
                per_part_multiplier_bp,
                sp_hit_milli,
            } => {
                self.as_feixiao_tempest_ultimate(
                    actor,
                    element,
                    base_multiplier_bp,
                    per_part_multiplier_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_b_skill_part2(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::FeixiaoWolfCurse {
                element,
                multiplier_bp,
                sp_hit_milli,
            } => {
                self.as_feixiao_wolf_curse(actor, element, multiplier_bp, sp_hit_milli);
                EnemyTurnFlow::Continue
            }
            Skill::InstigatorSingleDelayTrigger {
                element,
                multiplier_bp,
                sp_hit_milli,
                delay_bp,
                trigger_destruction,
            } => {
                self.as_instigator_single_delay_trigger(
                    actor,
                    element,
                    multiplier_bp,
                    sp_hit_milli,
                    delay_bp,
                    trigger_destruction,
                );
                EnemyTurnFlow::Continue
            }
            Skill::InstigatorFormShiftAoe {
                element,
                multiplier_bp,
                sp_hit_milli,
                next_form,
            } => {
                let allies: Vec<_> = self
                    .allies()
                    .filter(|&unit| self.can_enemy_target(unit))
                    .collect();
                let targets: Vec<_> = allies
                    .iter()
                    .map(|&unit| (unit, multiplier_bp, sp_hit_milli))
                    .collect();
                if let Some(&(primary, _, _)) = targets.first() {
                    self.resolve_official_enemy_multi_hit(actor, primary, &targets, element, None);
                }
                self.units[actor].enemy_state.as_instigator_form = next_form;
                EnemyTurnFlow::Continue
            }
            Skill::InstigatorSummonLotuses { phase2 } => {
                self.as_instigator_summon_lotuses(actor, phase2);
                EnemyTurnFlow::Continue
            }
            Skill::InstigatorPhase2AllDelayTrigger {
                element,
                multiplier_bp,
                delay_bp,
            } => {
                self.as_instigator_phase2_all_delay_trigger(
                    actor,
                    element,
                    multiplier_bp,
                    delay_bp,
                );
                EnemyTurnFlow::Continue
            }
            Skill::InstigatorLockAllies => {
                self.as_instigator_lock_allies(actor);
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }

    fn resolve_as_bosses_b_skill_part3(&mut self, actor: usize, skill: Skill) -> EnemyTurnFlow {
        match skill {
            Skill::InstigatorCalamityUltimate {
                element,
                low_mult_bp,
                high_mult_bp,
                sp_hit_milli,
            } => {
                self.as_instigator_calamity_ultimate(
                    actor,
                    element,
                    low_mult_bp,
                    high_mult_bp,
                    sp_hit_milli,
                );
                EnemyTurnFlow::Continue
            }
            _ => EnemyTurnFlow::Continue,
        }
    }
}
