//! Cyrene's heir ode effects and stat modifiers.

use crate::{Action, fixture::Element};

use super::{
    super::{
        self as official,
        super::{Battle, support::percentage_of},
        CombatPath, MechanicsStats,
    },
    Cyrene, Heir, TimeOde, heir, ode_active, zone_active,
};

impl MechanicsStats for Cyrene {
    fn memosprite_has_fixed_zero_speed(&self) -> bool {
        true
    }

    fn memosprite_is_backup(&self) -> bool {
        true
    }

    fn tracks_active_abilities(&self) -> bool {
        true
    }

    fn can_use_skill(&self, battle: &Battle<'_>, actor: usize) -> bool {
        !battle.units[actor].cyrene_state.transformed
    }

    fn memosprite_true_damage_bp(&self, battle: &Battle<'_>, owner: usize, _: usize) -> u32 {
        if !zone_active(battle, owner) {
            return 0;
        }
        self.true_bp
            + if self.eidolon >= 2 {
                600 * battle.units[owner].cyrene_state.blessed.len().min(4) as u32
            } else {
                0
            }
    }

    fn ally_damage_bonus_bp(
        &self,
        battle: &Battle<'_>,
        owner: usize,
        target: usize,
        _: Element,
    ) -> u32 {
        if !battle.is_targetable(owner) {
            return 0;
        }
        let speed_bonus = if self.causality && battle.speed_micros(owner) >= 180_000_000 {
            2_000
        } else {
            0
        };
        let earth = u32::from(official::dan_heng_permansor::cyrene_bondmate(
            battle, owner, target,
        )) * self.earth[0];
        self.damage_bp + speed_bonus + earth + self.ode_damage(battle, owner, target)
    }

    fn ally_skill_damage_bonus_bp(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        if !battle.plan.units[target]
            .combat_type
            .is_some_and(|kind| kind.path == CombatPath::Erudition)
        {
            return 0;
        }
        official::anaxa::cyrene_knowledge(battle, owner).map_or(0, |(_, skill_bp)| skill_bp)
    }

    fn ally_max_hp_bonus(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        if target == owner
            && battle.units[owner].cyrene_state.transformed
            && battle.active_memosprite(owner).is_some()
        {
            percentage_of(battle.plan.units[owner].stats.base_hp, self.pair_hp_bp)
        } else {
            0
        }
    }

    fn memosprite_max_hp_bonus(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        if battle.memosprite_owner(target) == Some(owner)
            && battle.units[owner].cyrene_state.transformed
        {
            percentage_of(battle.plan.units[target].stats.base_hp, self.pair_hp_bp)
        } else {
            0
        }
    }

    fn ally_crit_rate_bonus_bp(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        if target == owner || battle.memosprite_owner(target) == Some(owner) {
            return self.transformation_crit_bp
                * u32::from(battle.units[owner].cyrene_state.transformed);
        }
        self.ode_crit_rate(battle, owner, target)
    }

    fn ally_attack_bonus_flat(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        let knowledge = if battle.plan.units[target]
            .combat_type
            .is_some_and(|kind| kind.path == CombatPath::Erudition)
        {
            official::anaxa::cyrene_knowledge(battle, owner).map_or(0, |(attack_bp, _)| {
                percentage_of(battle.plan.units[target].stats.base_attack, attack_bp)
            })
        } else {
            0
        };
        knowledge + self.ode_attack(battle, owner, target)
    }

    fn ally_crit_damage_bonus_bp(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        self.ode_crit_damage(battle, owner, target)
    }

    fn target_defense_down_bp(&self, battle: &Battle<'_>, owner: usize, enemy: usize) -> u32 {
        battle
            .allies()
            .find(|&target| ode_active(battle, owner, target, Some(Heir::Trickery)))
            .map_or(0, |target| {
                self.trickery[if official::cipher::is_patron(battle, target, enemy) {
                    1
                } else {
                    2
                }]
            })
    }

    fn resistance_penetration_bp(
        &self,
        battle: &Battle<'_>,
        owner: usize,
        element: Element,
    ) -> u32 {
        self.penetration(battle, owner, element)
    }

    fn memosprite_resistance_penetration_bp(
        &self,
        battle: &Battle<'_>,
        owner: usize,
        element: Element,
    ) -> u32 {
        self.penetration(battle, owner, element)
    }

    fn tracks_action_end_reactions(&self) -> bool {
        true
    }
}

impl Cyrene {
    fn ode_damage(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        let ally = battle.memosprite_owner(target).unwrap_or(target);
        let kind = heir(battle, ally);
        if !ode_active(battle, owner, ally, kind) {
            return 0;
        }
        match kind {
            None => self.generic_ode_bp,
            Some(Heir::Romance) if official::aglaea::cyrene_romance_active(battle, ally) => {
                self.romance[1]
            }
            Some(Heir::Trickery) if target == ally => self.trickery[0],
            Some(Heir::Ocean) if target == ally => self.ocean[0],
            Some(Heir::Time)
                if target != ally && battle.current_action() != Some(Action::Ultimate) =>
            {
                self.time[0]
            }
            _ => 0,
        }
    }

    fn ode_attack(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        let ally = battle.memosprite_owner(target).unwrap_or(target);
        if ode_active(battle, owner, ally, Some(Heir::Genesis)) {
            return battle.active_memosprite(owner).map_or(0, |sprite| {
                percentage_of(battle.effective_max_hp(sprite), self.genesis[0])
            });
        }
        0
    }

    fn ode_crit_rate(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        let ally = battle.memosprite_owner(target).unwrap_or(target);
        if ode_active(battle, owner, ally, Some(Heir::Genesis)) {
            return battle.active_memosprite(owner).map_or(0, |sprite| {
                let rate =
                    battle.plan.units[sprite].stats.crit_rate_bp + self.transformation_crit_bp;
                percentage_of(rate.min(10_000), self.genesis[1])
            });
        }
        0
    }

    fn ode_crit_damage(&self, battle: &Battle<'_>, owner: usize, target: usize) -> u32 {
        if battle.allies().any(|ally| {
            ode_active(battle, owner, ally, Some(Heir::Law))
                && official::cerydra::holder(battle, ally) == Some(target)
        }) {
            return self.law[0];
        }
        0
    }

    pub(super) fn ode_defense(&self, battle: &Battle<'_>, owner: usize, actor: usize) -> u32 {
        let ally = battle.memosprite_owner(actor).unwrap_or(actor);
        if ode_active(battle, owner, ally, Some(Heir::Passage)) {
            self.passage[1]
        } else if ode_active(battle, owner, ally, Some(Heir::Romance))
            && official::aglaea::cyrene_romance_active(battle, ally)
        {
            self.romance[2]
        } else {
            0
        }
    }

    pub(super) fn apply_heir_ode(
        &self,
        battle: &mut Battle<'_>,
        owner: usize,
        target: usize,
        heir: Heir,
    ) {
        match heir {
            Heir::Romance => {
                official::aglaea::apply_cyrene_romance(battle, target, self.romance[0])
            }
            Heir::Strife => {
                battle.cleanse_crowd_control(owner, target);
                if let Some(rules) = battle.mechanics(target) {
                    rules.cyrene_ode_applied(battle, owner, target, [self.strife[0], 0, 0, 0]);
                }
            }
            Heir::Reason => {
                battle.restore_skill_points(owner, self.reason[3] as u8);
                battle.advance_ally_immediate(owner, target);
                official::anaxa::apply_cyrene_reason(battle, owner, target, self.reason);
            }
            Heir::Sky => battle.gain_energy(owner, target, self.sky[1]),
            Heir::Worldbearing => {
                if let Some(rules) = battle.mechanics(target) {
                    rules.cyrene_ode_applied(
                        battle,
                        owner,
                        target,
                        [self.worldbearing[6], 0, 0, 0],
                    );
                }
            }
            Heir::Ocean => official::hysilens::apply_cyrene_ocean(battle, target, self.ocean[3]),
            Heir::Earth => official::dan_heng_permansor::activate_cyrene_dragon(
                battle, owner, target, self.earth, true,
            ),
            _ => {}
        }
    }

    pub(super) fn on_any_ode(&self, battle: &mut Battle<'_>, owner: usize) {
        if let Some(target) = battle
            .allies()
            .find(|&ally| heir(battle, ally) == Some(Heir::Sky))
        {
            official::hyacine::apply_cyrene_sky(battle, target, self.sky[0]);
        }
        if let Some(target) = battle
            .allies()
            .find(|&ally| heir(battle, ally) == Some(Heir::Earth))
        {
            official::dan_heng_permansor::activate_cyrene_dragon(
                battle, owner, target, self.earth, false,
            );
        }
    }
}

pub(in super::super) fn active_ode_parameters(
    battle: &Battle<'_>,
    target: usize,
    form: &str,
) -> Option<(usize, [u32; 8])> {
    let family = Heir::for_form(form)?;
    battle.allies().find_map(|owner| {
        if !ode_active(battle, owner, target, Some(family)) {
            return None;
        }
        let rules = battle.mechanics(owner)?;
        Some((owner, rules.cyrene_ode_parameters(form)?))
    })
}

pub(in super::super) fn time_ode(battle: &Battle<'_>, target: usize) -> Option<TimeOde> {
    active_ode_parameters(battle, target, official::evernight::FORM).map(|(_, values)| TimeOde {
        memoria: values[1],
        crit_ratio_bp: values[2],
    })
}
