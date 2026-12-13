//! Official enemy weakness-broken lifecycle hook dispatcher.

mod elite;
mod finish;
mod passive_a;
mod passive_b;

use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EnemyActionSelector;

#[derive(Default)]
pub(super) struct BreakState {
    pub(super) had_enhanced: bool,
    pub(super) applied_safeguard_vuln: bool,
    pub(super) locked: Option<usize>,
    pub(super) multi_locked: Vec<usize>,
    pub(super) had_counter: bool,
    pub(super) extra_break_delay_bp: u16,
    pub(super) peacock_break_hits: Option<(usize, u32)>,
    pub(super) starcrusher_break_splash: Option<(u16, u8, u32, u8, u32)>,
}

impl Battle<'_> {
    pub(in crate::battle) fn on_enemy_weakness_broken(&mut self, actor: usize, target: usize) {
        if self.dispatch_enemy_weakness_broken(actor, target) {
            return;
        }
        let (elite_kind, passive) = match &self.plan.units[target].kit {
            Kit::OfficialEnemy(kit) => (
                match &kit.selector {
                    EnemyActionSelector::Elite(kind) => Some(*kind),
                    _ => None,
                },
                kit.passive,
            ),
            _ => return,
        };
        let mut bs = BreakState::default();
        self.on_enemy_weakness_broken_elite(target, elite_kind, passive, &mut bs);
        self.on_enemy_weakness_broken_passive_a1(actor, target, passive, &mut bs);
        self.on_enemy_weakness_broken_passive_a2(actor, target, passive, &mut bs);
        self.on_enemy_weakness_broken_passive_b1(actor, target, passive, &mut bs);
        self.on_enemy_weakness_broken_passive_b2(actor, target, passive, &mut bs);
        self.on_enemy_weakness_broken_passive_b3(actor, target, passive, &mut bs);
        self.on_enemy_weakness_broken_passive_b4(actor, target, passive, &mut bs);
        self.finish_weakness_broken_splashes(actor, target, elite_kind, passive, &mut bs);
        self.finish_weakness_broken_statuses(actor, target, bs);
    }
}
