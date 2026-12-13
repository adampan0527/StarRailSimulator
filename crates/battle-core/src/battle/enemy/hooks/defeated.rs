//! Official enemy defeat lifecycle hook dispatcher.

mod cleanup;
mod passive_a;
mod passive_b;

use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyPassiveKind;

impl Battle<'_> {
    pub(in crate::battle) fn on_official_enemy_defeated(
        &mut self,
        dead_enemy: usize,
        killer: usize,
    ) {
        if self.cleanup_defeated_enemy_marks(dead_enemy, killer) {
            return;
        }
        self.cleanup_defeated_enemy_summons(dead_enemy, killer);
        if !self.units[dead_enemy].enemy_state.deathrattle_triggered {
            let passive = match &self.plan.units[dead_enemy].kit {
                Kit::OfficialEnemy(kit) => kit.passive,
                _ => EnemyPassiveKind::None,
            };
            self.dispatch_defeated_enemy_passive(dead_enemy, killer, passive);
        }
        self.sweep_vanity_only_enemies(killer);
    }

    fn dispatch_defeated_enemy_passive(
        &mut self,
        dead_enemy: usize,
        killer: usize,
        passive: EnemyPassiveKind,
    ) {
        if self.on_enemy_defeated_passive_part_1(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_2(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_3(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_4(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_5(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_6(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_7(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_8(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_9(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_10(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_11(dead_enemy, killer, passive) {
            return;
        }
        if self.on_enemy_defeated_passive_part_12(dead_enemy, killer, passive) {
            return;
        }
        let _ = self.on_enemy_defeated_passive_part_13(dead_enemy, killer, passive);
    }
}
