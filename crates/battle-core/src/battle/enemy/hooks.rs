//! Lifecycle hook dispatch entry points for migrated official enemy modules.
//! Dispatches to region modules first; returns false when an enemy still uses legacy resolve.rs hooks.

mod attacked;
mod break_recovered;
mod defeated;
mod mechanics_1;
mod mechanics_2;
mod mechanics_3;
mod mechanics_4;
mod mechanics_5;
mod mechanics_6;
mod mechanics_7;
mod weakness_broken;

use crate::battle::{Battle, Kit};

use super::{EnemyActionSelector, OfficialEnemyKit};

impl Battle<'_> {
    pub(in crate::battle) fn dispatch_enemy_weakness_broken(
        &mut self,
        _actor: usize,
        target: usize,
    ) -> bool {
        let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit else {
            return false;
        };
        let _ = (kit.passive, &kit.selector);
        false
    }

    pub(in crate::battle) fn dispatch_enemy_break_recovered(&mut self, actor: usize) -> bool {
        let Kit::OfficialEnemy(kit) = &self.plan.units[actor].kit else {
            return false;
        };
        let _ = &kit.selector;
        false
    }

    pub(in crate::battle) fn dispatch_enemy_defeated(
        &mut self,
        dead_enemy: usize,
        _killer: usize,
    ) -> bool {
        let Kit::OfficialEnemy(kit) = &self.plan.units[dead_enemy].kit else {
            return false;
        };
        let _ = (kit.passive, &kit.selector);
        false
    }

    pub(in crate::battle) fn dispatch_boss_phase_changed(
        &mut self,
        target: usize,
        _new_phase: u8,
    ) -> bool {
        let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit else {
            return false;
        };
        let _ = &kit.selector;
        false
    }

    pub(in crate::battle) fn dispatch_enemies_attacked_by_ally(
        &mut self,
        _attacker: usize,
        _attacked_enemies: &[usize],
    ) {
        let _ = EnemyActionSelector::Sequence(Vec::new());
    }

    pub(in crate::battle) fn dispatch_enemy_allow_action(
        &mut self,
        _actor: usize,
        _kit: &OfficialEnemyKit,
    ) -> bool {
        false
    }

    pub(in crate::battle) fn dispatch_enemy_expire_buffs(&mut self, _actor: usize) {}
}
