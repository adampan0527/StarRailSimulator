//! Shared post-hit and on-hit status/DoT application helpers for official enemy attacks.
//! Does not resolve damage rolls or enemy-specific skill trees.

use crate::{
    Action,
    battle::{
        Battle, Kit,
        combat_status::DebuffKind,
        periodic::{DotScale, SkillDot},
    },
    fixture::Element,
};

use super::{EnemyDebuffKind, EnemyDotScale, EnemyDotSpec, EnemyOnHit, EnemyPassiveKind};

impl Battle<'_> {
    pub(in crate::battle) fn apply_enemy_dot_spec(
        &mut self,
        actor: usize,
        target: usize,
        spec: EnemyDotSpec,
    ) {
        if self.units[target].hp == 0 {
            return;
        }
        let damage = match spec.scale {
            EnemyDotScale::Attack(bp) => DotScale::Attack(bp),
            EnemyDotScale::TargetMaxHp(hp_bp) => DotScale::TargetHp {
                hp_bp,
                attack_cap_bp: u16::MAX,
            },
            EnemyDotScale::TargetMaxHpCapped {
                hp_bp,
                attack_cap_bp,
            } => DotScale::TargetHp {
                hp_bp,
                attack_cap_bp,
            },
        };
        self.apply_skill_dot(
            actor,
            target,
            spec.base_chance_bp,
            SkillDot {
                element: spec.element,
                damage,
                origin: Action::Basic,
                turns: spec.turns,
                max_stacks: spec.max_stacks,
            },
        );
    }

    pub(in crate::battle) fn apply_enemy_post_hit_effects(
        &mut self,
        actor: usize,
        target: usize,
        on_hit: Option<EnemyOnHit>,
    ) {
        if self.units[target].hp == 0 {
            return;
        }
        let upgraded_reverberation = self.trigger_reverberation_on_hit(actor, target);
        self.wake_alien_dream(target);
        if self.units[actor]
            .enemy_state
            .nikador_titan_imprison_this_action
        {
            let delay_bp = match &self.plan.units[actor].kit {
                Kit::OfficialEnemy(kit) => match kit.passive {
                    EnemyPassiveKind::NikadorBoss {
                        titan_break_delay_bp,
                        ..
                    } => titan_break_delay_bp,
                    _ => 3_000,
                },
                _ => 3_000,
            };
            self.apply_enemy_on_hit_effect(
                actor,
                target,
                EnemyOnHit::Imprisonment {
                    base_chance_bp: 10_000,
                    delay_bp,
                    slow_bp: 1_000,
                },
                upgraded_reverberation,
            );
        }
        if matches!(
            &self.plan.units[actor].kit,
            Kit::OfficialEnemy(kit)
                if matches!(
                    kit.passive,
                    EnemyPassiveKind::PolluxBoss { .. } | EnemyPassiveKind::PolluxArmSharedHp { .. }
                )
        ) && self.is_party_unit(target)
        {
            self.units[target].pollux_thirst_blood = true;
        }
        let Some(effect) = on_hit else {
            return;
        };
        self.apply_enemy_on_hit_effect(actor, target, effect, upgraded_reverberation);
    }

    #[expect(clippy::too_many_lines)]
    pub(in crate::battle) fn apply_enemy_on_hit_effect(
        &mut self,
        actor: usize,
        target: usize,
        effect: EnemyOnHit,
        upgraded_reverberation: bool,
    ) {
        if self.units[target].hp == 0 {
            return;
        }
        match effect {
            EnemyOnHit::Debuff {
                kind,
                base_chance_bp,
                magnitude_bp,
                turns,
            } => {
                if self.roll_status(actor, target, base_chance_bp, false) {
                    let debuff_kind = match kind {
                        EnemyDebuffKind::DefenseDown => DebuffKind::DefenseDown,
                        EnemyDebuffKind::Slow => DebuffKind::Slow,
                        EnemyDebuffKind::Weaken => DebuffKind::Weaken,
                        EnemyDebuffKind::EffectResistanceDown => DebuffKind::EffectResistanceDown,
                        EnemyDebuffKind::Vulnerability => DebuffKind::Vulnerability,
                    };
                    self.apply_debuff(actor, target, debuff_kind, magnitude_bp, turns);
                }
            }
            EnemyOnHit::ActionDelay {
                base_chance_bp,
                delay_bp,
            } => {
                if self.roll_status(actor, target, base_chance_bp, false) {
                    self.delay_action(actor, target, delay_bp);
                }
            }
            EnemyOnHit::Dot {
                element,
                scale,
                base_chance_bp,
                turns,
            } => {
                let (damage, max_stacks) = match scale {
                    EnemyDotScale::Attack(bp) => (DotScale::Attack(bp), 5),
                    EnemyDotScale::TargetMaxHp(hp_bp) => (
                        DotScale::TargetHp {
                            hp_bp,
                            attack_cap_bp: u16::MAX,
                        },
                        5,
                    ),
                    EnemyDotScale::TargetMaxHpCapped {
                        hp_bp,
                        attack_cap_bp,
                    } => (
                        DotScale::TargetHp {
                            hp_bp,
                            attack_cap_bp,
                        },
                        1,
                    ),
                };
                self.apply_skill_dot(
                    actor,
                    target,
                    base_chance_bp,
                    SkillDot {
                        element,
                        damage,
                        origin: Action::Basic,
                        turns,
                        max_stacks,
                    },
                );
            }
            EnemyOnHit::WindShearStacks {
                stacks,
                scale,
                base_chance_bp,
                turns,
                max_stacks,
            } => {
                let damage = match scale {
                    EnemyDotScale::Attack(bp) => DotScale::Attack(bp),
                    EnemyDotScale::TargetMaxHp(hp_bp) => DotScale::TargetHp {
                        hp_bp,
                        attack_cap_bp: u16::MAX,
                    },
                    EnemyDotScale::TargetMaxHpCapped {
                        hp_bp,
                        attack_cap_bp,
                    } => DotScale::TargetHp {
                        hp_bp,
                        attack_cap_bp,
                    },
                };
                for _ in 0..stacks {
                    self.apply_skill_dot(
                        actor,
                        target,
                        base_chance_bp,
                        SkillDot {
                            element: Element::Wind,
                            damage,
                            origin: Action::Basic,
                            turns,
                            max_stacks,
                        },
                    );
                }
            }
            EnemyOnHit::Reverberation {
                base_chance_bp,
                turns,
                shake_delay_bp,
            } => {
                if !upgraded_reverberation
                    && !self.has_reverberation_or_strong(target)
                    && self.roll_status(actor, target, base_chance_bp, false)
                {
                    self.apply_debuff(
                        actor,
                        target,
                        DebuffKind::Reverberation,
                        u32::from(shake_delay_bp),
                        turns,
                    );
                }
            }
            EnemyOnHit::Freeze {
                base_chance_bp,
                damage_multiplier_bp,
                turns,
            } => {
                self.apply_skill_freeze(
                    actor,
                    target,
                    base_chance_bp,
                    turns,
                    damage_multiplier_bp,
                    Action::Basic,
                );
            }
            EnemyOnHit::Entanglement {
                base_chance_bp,
                delay_bp,
                damage_multiplier_bp,
            } => {
                if self.roll_status(actor, target, base_chance_bp, true) {
                    self.apply_enemy_entanglement(actor, target, delay_bp, damage_multiplier_bp);
                }
            }
            EnemyOnHit::Imprisonment {
                base_chance_bp,
                delay_bp,
                slow_bp,
            } => {
                if !self.has_skill_imprisonment_from(actor, target)
                    && self.roll_status(actor, target, base_chance_bp, true)
                {
                    self.apply_skill_imprisonment(actor, target, slow_bp, delay_bp);
                }
            }
            EnemyOnHit::Terrified { base_chance_bp } => {
                if !self.has_terrified_or_fear(target)
                    && self.roll_status(actor, target, base_chance_bp, false)
                {
                    self.apply_terrified(actor, target);
                }
            }
            EnemyOnHit::Outrage {
                base_chance_bp,
                turns,
            } => {
                if self.roll_status(actor, target, base_chance_bp, true) {
                    self.apply_debuff(actor, target, DebuffKind::Outrage, 0, turns);
                }
            }
            EnemyOnHit::DetonateMark {
                base_chance_bp,
                multiplier_bp,
                charges,
                turns,
            } => {
                if self.roll_status(actor, target, base_chance_bp, false) {
                    self.apply_detonate_mark(actor, target, multiplier_bp, charges, turns);
                }
            }
            EnemyOnHit::DeepFreeze {
                base_chance_bp,
                slow_per_stack_bp,
                ice_res_down_per_stack_bp,
                max_stacks,
            } => {
                if self.roll_status(actor, target, base_chance_bp, false) {
                    self.apply_deep_freeze(
                        actor,
                        target,
                        slow_per_stack_bp,
                        ice_res_down_per_stack_bp,
                        max_stacks,
                    );
                }
            }
            EnemyOnHit::StrongReverberation {
                base_chance_bp,
                delay_bp,
                turns,
            } => {
                if self.roll_status(actor, target, base_chance_bp, true)
                    && self.apply_debuff(actor, target, DebuffKind::StrongReverberation, 0, turns)
                {
                    if delay_bp > 0 {
                        self.delay_action(actor, target, delay_bp);
                    }
                    self.notify_enemies_strong_reverberation(target);
                }
            }
        }
    }
}
