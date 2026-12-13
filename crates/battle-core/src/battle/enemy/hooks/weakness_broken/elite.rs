//! Elite AI weakness-broken handlers.

use crate::battle::Battle;
use crate::battle::Kit;
use crate::battle::enemy::EliteAiKind;
use crate::battle::enemy::EnemyPassiveKind;
use crate::fixture::Element;

use super::BreakState;

impl Battle<'_> {
    pub(super) fn on_enemy_weakness_broken_elite(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) {
        if self.on_enemy_weakness_broken_elite_part_1(target, elite_kind, passive, bs) {
            return;
        }
        if self.on_enemy_weakness_broken_elite_part_2(target, elite_kind, passive, bs) {
            return;
        }
        if self.on_enemy_weakness_broken_elite_part_3(target, elite_kind, passive, bs) {
            return;
        }
        if self.on_enemy_weakness_broken_elite_part_4(target, elite_kind, passive, bs) {
            return;
        }
        if self.on_enemy_weakness_broken_elite_part_5(target, elite_kind, passive, bs) {
            return;
        }
        if self.on_enemy_weakness_broken_elite_part_6(target, elite_kind, passive, bs) {
            return;
        }
        if self.on_enemy_weakness_broken_elite_part_7(target, elite_kind, passive, bs) {
            return;
        }
        let _ = self.on_enemy_weakness_broken_elite_part_8(target, elite_kind, passive, bs);
    }

    fn on_enemy_weakness_broken_elite_part_1(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Automaton(
                crate::battle::enemy::jarilo::automaton::Ai::AutomatonDirewolf,
            ))) => {
                // Direwolf clears pending Skill11 insert on break, preserving target lock.
                state.aux_flag = false;
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(
                crate::battle::enemy::jarilo::fragmentum::Ai::SearingProwler,
            ))) => {
                bs.had_enhanced = state.enhanced_state
                    || state.attack_bonus_bp > 0
                    || state.speed_bonus_micros > 0
                    || state.temp_damage_stacks > 0;
                if state.enhanced_state {
                    state.aux_flag = true; // Burning_CD active for 1 attack
                }
                state.enhanced_state = false;
                state.attack_bonus_bp = 0;
                state.speed_bonus_micros = 0;
                state.temp_damage_stacks = 0;
                state.temp_damage_per_stack_bp = 0;
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(
                crate::battle::enemy::jarilo::fragmentum::Ai::Stormbringer,
            ))) => {
                state.ai_phase = 3;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                bs.had_enhanced = state.temp_attack_stacks > 0;
                state.temp_attack_stacks = 0;
                state.temp_attack_per_stack_bp = 0;
                bs.multi_locked = std::mem::take(&mut state.multi_locked_targets);
                bs.extra_break_delay_bp = 5_000;
                true
            }
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Aurumaton(
                crate::battle::enemy::luofu::aurumaton::Ai::AurumatonSpectralEnvoy,
            ))) => {
                if matches!(state.ai_flag, 2 | 4) {
                    state.ai_flag -= 1;
                }
                state.aux_flag = false;
                state.extra_action_enabled = true;
                bs.locked = state.locked_target.take();
                true
            }
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Abundance(
                crate::battle::enemy::luofu::abundance::Ai::MaleficApe,
            ))) => {
                if state.ai_flag == 8 {
                    state.ai_flag = 1;
                    state.aux_flag = false;
                }
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(
                crate::battle::enemy::jarilo::fragmentum::Ai::DecayingShadow,
            ))) => {
                bs.had_enhanced = state.enhanced_state || state.aux_counter > 0;
                state.enhanced_state = false;
                state.aux_counter = 0;
                state.ai_flag = if state.ai_flag <= 1 {
                    1
                } else if state.ai_flag <= 5 {
                    4
                } else {
                    1
                };
                bs.extra_break_delay_bp = 2_500;
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(
                crate::battle::enemy::jarilo::fragmentum::Ai::GuardianShadow,
            ))) => {
                // Edicts are cleared below after releasing the mutable borrow on state.
                true
            }
            _ => false,
        }
    }

    fn on_enemy_weakness_broken_elite_part_2(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Abundance(
                crate::battle::enemy::luofu::abundance::Ai::TheAscended,
            ))) => {
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                if state.ai_flag == 5 {
                    state.ai_flag = 4;
                }
                true
            }
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Borisin(
                crate::battle::enemy::luofu::borisin::Ai::HowlingCasket,
            ))) => {
                bs.had_enhanced = state.enhanced_state;
                if state.enhanced_state {
                    state.enhanced_state = false;
                    state.speed_ratio_bonus_bp = 0;
                    state.extra_action_enabled = true;
                    state.ai_phase = 1;
                    state.ai_flag = 1;
                }
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Troupe(
                crate::battle::enemy::penacony::troupe::Ai::BeyondOvercooked,
            ))) => {
                let overload_threshold = match &self.plan.units[target].kit {
                    Kit::OfficialEnemy(kit) => match kit.passive {
                        EnemyPassiveKind::StoveHeating {
                            overload_threshold, ..
                        } => overload_threshold,
                        _ => 6,
                    },
                    _ => 6,
                };
                if state.enhanced_state && state.aux_counter >= overload_threshold.saturating_sub(1)
                {
                    // OnBeingBreak intentionally skips reset when already at 5+ stacks in Fury,
                    // allowing the breaking 6th hit to trigger Kitchen Mishap immediately after.
                } else {
                    bs.had_enhanced = state.enhanced_state;
                    state.aux_flag = true;
                    state.aux_counter = 0;
                    state.enhanced_state = false;
                    state.extra_action_enabled = true;
                }
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Order(
                crate::battle::enemy::penacony::order::Ai::PastConfinedAndCaged,
            ))) => {
                if state.enhanced_state {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 7;
                    bs.multi_locked = std::mem::take(&mut state.multi_locked_targets);
                    if let Kit::OfficialEnemy(kit) = &self.plan.units[target].kit
                        && let EnemyPassiveKind::ChainLockCounter { break_delay_bp, .. } =
                            kit.passive
                    {
                        bs.extra_break_delay_bp = break_delay_bp;
                    }
                }
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Order(
                crate::battle::enemy::penacony::order::Ai::PresentInebriatedInRevelry,
            ))) => {
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 7;
                bs.multi_locked = std::mem::take(&mut state.multi_locked_targets);
                true
            }
            _ => false,
        }
    }

    fn on_enemy_weakness_broken_elite_part_3(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Meme(
                crate::battle::enemy::penacony::meme::Ai::ShellOfFadedRage,
            ))) => {
                bs.had_enhanced = state.aux_counter > 0;
                state.aux_counter = 0;
                state.ai_flag = 1;
                // Safeguard break delay & vulnerability are handled in the passive match below.
                true
            }
            Some(
                EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Silvermane(
                    crate::battle::enemy::jarilo::silvermane::Ai::Vagrant,
                ))
                | EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Silvermane(
                    crate::battle::enemy::jarilo::silvermane::Ai::SilvermaneCannoneer,
                ))
                | EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(
                    crate::battle::enemy::jarilo::fragmentum::Ai::MaskOfNoThought,
                ))
                | EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Abundance(
                    crate::battle::enemy::luofu::abundance::Ai::MaraStruckSoldier,
                ))
                | EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Abundance(
                    crate::battle::enemy::luofu::abundance::Ai::InternalAlchemist,
                ))
                | EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Abundance(
                    crate::battle::enemy::luofu::abundance::Ai::MaraStruckWarden,
                )),
            ) => {
                // None of these units reset AI state or dispellable buffs on break;
                // Silvermane Cannoneer's Supporting Fire link is cleared below.
                true
            }
            _ if matches!(passive, EnemyPassiveKind::DeathrattleExplodeAdjacent { .. }) => {
                // Automaton Spider preserves Charge state through Weakness Break.
                true
            }
            Some(EliteAiKind::HertaStation(ai))
                if let Some(cleared) =
                    crate::battle::enemy::herta_station::on_weakness_broken(ai, state) =>
            {
                bs.had_enhanced = cleared;
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Automaton(
                crate::battle::enemy::jarilo::automaton::Ai::AutomatonGrizzly,
            ))) => {
                // Monster_Mecha03_00_BreakResetCharge: if Overloaded (W1_Mecha02_AttackBuff), clear buff and reset AIFlag=4.
                if state.temp_damage_stacks > 0 {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                    state.temp_damage_stacks = 0;
                    state.temp_damage_per_stack_bp = 0;
                    state.ai_flag = 4;
                }
                true
            }
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Abundance(
                crate::battle::enemy::luofu::abundance::Ai::DisciplesShapeShifter,
            ))) => {
                // Neither W2_Abomi04_00_AICounter nor Draining Hit clears on Weakness Break.
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Silvermane(
                crate::battle::enemy::jarilo::silvermane::Ai::SeniorStaffTeamLeader,
            ))) => {
                // Monster_W1_Mecha03_02_ResetAI: AIFlag <= 5 -> 9, else -> 10; clears ChargeEffect.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = if state.ai_flag <= 5 { 9 } else { 10 };
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Fragmentum(
                crate::battle::enemy::jarilo::fragmentum::Ai::FrigidProwler,
            ))) => {
                bs.had_enhanced = state.attack_bonus_bp > 0;
                state.attack_bonus_bp = 0;
                bs.locked = state.locked_target.take();
                true
            }
            _ => false,
        }
    }

    fn on_enemy_weakness_broken_elite_part_4(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Aurumaton(
                crate::battle::enemy::luofu::aurumaton::Ai::AurumatonGatekeeper,
            ))) => {
                // Sanction Rate accumulation persists across weakness break.
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Troupe(
                crate::battle::enemy::penacony::troupe::Ai::SweetGorilla,
            ))) => {
                state.toughness_locked = false;
                if state.enhanced_state {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 6;
                }
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Order(
                crate::battle::enemy::penacony::order::Ai::TomorrowInHarmoniousChords,
            ))) => {
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 1;
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Troupe(
                crate::battle::enemy::penacony::troupe::Ai::MrDomescreen,
            ))) => {
                // OnModifierOnStack(Break) forces FlopSide = -1 (Fright Channel) and resets AIFlag = 0.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 0;
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Troupe(
                crate::battle::enemy::penacony::troupe::Ai::WinderGoon,
            ))) => {
                // OnBeingBreak clears Charge, removes OneMorePerTurn, and resets AIFlag = 1.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.extra_action_enabled = false;
                state.ai_flag = 1;
                true
            }
            Some(
                EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Meme(
                    crate::battle::enemy::penacony::meme::Ai::InsatiableVanity,
                ))
                | EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Abundance(
                    crate::battle::enemy::luofu::abundance::Ai::WoodenLupus,
                )),
            ) => {
                // Neither Insatiable Vanity nor Wooden Lupus resets AI state on Break.
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::Minions(
                crate::battle::enemy::amphoreus::minions::Ai::GoldenBloodPheasant,
            ))) => {
                // MMonster_W4_Turkey_00_Skill02_Power: OnBeingBreak -> RemoveSelfModifier.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                true
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::Minions(
                crate::battle::enemy::erxiang::minions::Ai::CivilianMech,
            ))) => {
                // Monster_W3_Clock_03_Initiate_02: OnBeingBreak clears Charge, Is_BeingAttacked, Is_Traitor, resets AIFlag = 1.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.aux_flag = false;
                state.aux_counter = 0;
                state.ai_flag = 1;
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::Minions(
                crate::battle::enemy::amphoreus::minions::Ai::BlackTideAxe,
            ))) => {
                // OnBeingBreak aborts revenge if triggered (handled via abort_black_tide_revenge_if_triggered below).
                true
            }
            _ => false,
        }
    }

    fn on_enemy_weakness_broken_elite_part_5(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::Minions(
                crate::battle::enemy::amphoreus::minions::Ai::BlackTideScholar,
            ))) => {
                if state.stealth {
                    bs.had_enhanced = true;
                    state.stealth = false;
                    state.stealth_break_vuln_pending_clear = true;
                    if let EnemyPassiveKind::BlackTideStealth {
                        break_delay_bp,
                        vulnerability_bp,
                    } = passive
                    {
                        state.incoming_vulnerability_bp = vulnerability_bp;
                        bs.extra_break_delay_bp =
                            bs.extra_break_delay_bp.saturating_add(break_delay_bp);
                    }
                }
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::Minions(
                crate::battle::enemy::amphoreus::minions::Ai::MirageChild,
            ))) => {
                // OnBeingBreak clears 向蜃楼冲锋 (handled via clear_mirage_command below).
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesA(
                crate::battle::enemy::amphoreus::elites_a::Ai::BlackTideDevourer,
            ))) => {
                // OnBeingBreak: Charge_Enhance clears; Charge_Complete resets AIFlag=4.
                if state.aux_flag {
                    bs.had_enhanced = true;
                    state.aux_flag = false;
                }
                if state.enhanced_state {
                    state.ai_flag = 4;
                }
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesA(
                crate::battle::enemy::amphoreus::elites_a::Ai::BlackTideClaymore,
            ))) => {
                // OnBeingBreak during Duel triggers Skill02_InsertAbility (handled below via finish_claymore_deadlock).
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesA(
                crate::battle::enemy::amphoreus::elites_a::Ai::BlackSunGriffin,
            ))) => {
                // OnBeingBreak: resets AIFlag=1, clears Skill03_Enhance, restores OneMorePerTurn.
                if state.enhanced_state {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                }
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesA(
                crate::battle::enemy::amphoreus::elites_a::Ai::HurricaneMother,
            ))) => {
                // OnBeingBreak during Gestation triggers Skill05_Insert (handled below).
                true
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::ElitesA(
                crate::battle::enemy::erxiang::elites_a::Ai::RockRebel,
            ))) => {
                // MModifier_Monster_W4_Claymore_02_Skill03_Aim: OnBeingBreak removes charge,
                // resets AIFlag = 2, restores OneMorePerTurn.
                if state.enhanced_state {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 2;
                    state.extra_action_enabled = true;
                }
                true
            }
            _ => false,
        }
    }

    fn on_enemy_weakness_broken_elite_part_6(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::ElitesA(
                crate::battle::enemy::erxiang::elites_a::Ai::PalettePeacock,
            ))) => {
                // ColorStateController OnBeingBreak removes +40% AllRes; RemoveOneMore removes OneMorePerTurn.
                state.all_res_bonus_bp = 0;
                state.extra_action_enabled = false;
                if state.peacock_colorful && !state.peacock_pigments.is_empty() {
                    let remaining_pigments = state.peacock_pigments.len();
                    state.peacock_pigments.clear();
                    if let EnemyPassiveKind::PalettePeacock {
                        color_break_max_hp_bp,
                        ..
                    } = passive
                    {
                        bs.peacock_break_hits = Some((remaining_pigments, color_break_max_hp_bp));
                    }
                }
                true
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::ElitesA(
                crate::battle::enemy::erxiang::elites_a::Ai::DawnRanger,
            ))) => {
                // MMonster_W5_Ranger_00_BreakListener + Shield OnBeingBreak:
                // clears Shield, restores OneMorePerTurn, resets AIFlag = 1.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.toughness_locked = false;
                state.control_immune = false;
                state.aux_counter = 0;
                state.ai_flag = 1;
                state.extra_action_enabled = true;
                true
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::ElitesB(
                crate::battle::enemy::erxiang::elites_b::Ai::XpElite0203,
            ))) => {
                // Monster_XP_Elite02_03_PhaseControl + ChargeEffect: OnBeingBreak clears Charge;
                // if AIFlag == 5, resets AIFlag = 7.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                if state.ai_flag == 5 {
                    state.ai_flag = 7;
                }
                true
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::ElitesB(
                crate::battle::enemy::erxiang::elites_b::Ai::W5Eater,
            ))) => {
                // MMonster_W5_Eater_00_Skill02_Eater: OnBeingBreak releases devour & grants Skill03 buff (handled below).
                true
            }
            Some(EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::ElitesB(
                crate::battle::enemy::erxiang::elites_b::Ai::W5Snakeman,
            ))) => {
                // MMonster_W5_Snakeman_00_Break + ChargeEffect: OnBeingBreak resets AIFlag = 1, clears Charge,
                // and removes Fossil01 from all allies with 100% action advance (handled below).
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.ai_flag = 1;
                true
            }
            Some(
                EliteAiKind::Erxiang(crate::battle::enemy::erxiang::Ai::ElitesB(
                    crate::battle::enemy::erxiang::elites_b::Ai::W4Claymore04,
                ))
                | EliteAiKind::W5Guardian,
            ) => {
                // Beacon uses Honor depletion (not Break) to exit Charge; Guardian does not reset on Break.
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesB(
                crate::battle::enemy::amphoreus::elites_b::Ai::StrifeClaymore,
            ))) => {
                // MModifier_Monster_W4_Claymore_00_Skill03_Aim: OnBeingBreak resets AIFlag=1, restores OneMorePerTurn.
                if state.enhanced_state {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 1;
                    state.extra_action_enabled = true;
                }
                true
            }
            _ => false,
        }
    }

    fn on_enemy_weakness_broken_elite_part_7(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesB(
                crate::battle::enemy::amphoreus::elites_b::Ai::SunGriffin,
            ))) => {
                // MMonster_W4_Griffin_00_Status: OnBeingBreak decrements AIFlag if 2|4, resets to 1 if 5,
                // restores OneMorePerTurn, clears UltraReady & SignOnAvatar.
                if matches!(state.ai_flag, 2 | 4) {
                    state.ai_flag -= 1;
                } else if state.ai_flag == 5 {
                    state.ai_flag = 1;
                }
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.extra_action_enabled = true;
                bs.locked = state.locked_target.take();
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesB(
                crate::battle::enemy::amphoreus::elites_b::Ai::MoonUnicorn,
            ))) => {
                // MMonster_W4_Unicorn_00_Status: OnBeingBreak decrements AIFlag if 2|5, sets 4 if 3,
                // restores OneMorePerTurn, clears UltraReady & SignOnAvatar/SignOnAvatar2.
                if matches!(state.ai_flag, 2 | 5) {
                    state.ai_flag -= 1;
                } else if state.ai_flag == 3 {
                    state.ai_flag = 4;
                }
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.extra_action_enabled = true;
                bs.multi_locked = std::mem::take(&mut state.multi_locked_targets);
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesA(
                crate::battle::enemy::amphoreus::elites_a::Ai::LadyOfCrashingWaves,
            ))) => {
                // MMonster_W4_Manta_00_Charge: OnBeingBreak -> OnDestroy restores OneMorePerTurn & resets AIFlag=1.
                if state.enhanced_state {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                    state.ai_flag = 1;
                    state.extra_action_enabled = true;
                }
                true
            }
            Some(EliteAiKind::Amphoreus(crate::battle::enemy::amphoreus::Ai::ElitesB(
                crate::battle::enemy::amphoreus::elites_b::Ai::GoldenBloodSerpent,
            ))) => {
                // MMonster_W4_Serpent_00_Charge: OnBeingBreak -> OnDestroy sets AIFlag = (3|4 => 4, else 1),
                // restores OneMorePerTurn, clears charge stacks.
                if state.enhanced_state {
                    bs.had_enhanced = true;
                    state.enhanced_state = false;
                    state.aux_counter = 0;
                    state.extra_action_enabled = true;
                    state.ai_flag = if matches!(state.ai_flag, 3 | 4) { 4 } else { 1 };
                }
                true
            }
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::Meme(
                crate::battle::enemy::penacony::meme::Ai::MirrorMeme,
            ))) => {
                // 3012010: revert copied form on Weakness Break.
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                state.dynamic_weaknesses = [false; Element::COUNT];
                state.mirror_copied_element = None;
                state.mirror_copied_multiplier_bp = 0;
                state.mirror_copied_sp_milli = 0;
                state.mirror_copied_blast = false;
                state.ai_flag = 1;
                true
            }
            _ => false,
        }
    }

    fn on_enemy_weakness_broken_elite_part_8(
        &mut self,
        target: usize,
        elite_kind: Option<EliteAiKind>,
        passive: EnemyPassiveKind,
        bs: &mut BreakState,
    ) -> bool {
        let state = &mut self.units[target].enemy_state;
        let _ = (&mut *bs, passive);
        match elite_kind {
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Cocolia,
            ))) => {
                // Boss_Cocolia_P1_StanceBreakInsert: cancel charge & Skill05 buff, reset AIFlag=1.
                bs.had_enhanced = state.enhanced_state || state.enhanced_damage_bonus_bp > 0;
                state.enhanced_state = false;
                state.enhanced_damage_bonus_bp = 0;
                state.ai_flag = 1;
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Gepard,
            ))) => {
                // MMonster_W1_Gepard_00_ListenSelfBreak: reset Gepard_AICounter = 1.
                state.ai_flag = 1;
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Bronya,
            ))) => {
                // MMonster_W1_Bronya_00_ListenSelfBreak: +50% break delay, reset SummonMode=0, Act2=2.
                bs.extra_break_delay_bp = bs.extra_break_delay_bp.saturating_add(5_000);
                state.aux_flag = false;
                state.ai_flag = 2;
                true
            }
            Some(EliteAiKind::Jarilo(crate::battle::enemy::jarilo::Ai::Boss(
                crate::battle::enemy::jarilo::bosses::Ai::Svarog,
            ))) => {
                // Svarog does not reset DecisionFlag on Break.
                true
            }
            Some(EliteAiKind::SvarogArm) => {
                // Monster_W1_SvarogPart_00_Break: +50% break delay; capture released below.
                bs.extra_break_delay_bp = bs.extra_break_delay_bp.saturating_add(5_000);
                bs.had_enhanced = state.enhanced_state || state.svarog_captured_ally.is_some();
                state.enhanced_state = false;
                state.aux_flag = true;
                true
            }
            _ if matches!(
                passive,
                EnemyPassiveKind::PerformancePoint { .. }
                    | EnemyPassiveKind::MagicalTroupeWeather { .. }
            ) =>
            {
                // IPC Grunts (8032010 / 8032020) and Magical Troupe (5012100) do not reset
                // enhanced_state on Weakness Break (Magical Troupe reverts Sun -> Rain at own turn start).
                true
            }
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Boss(
                crate::battle::enemy::luofu::bosses::Ai::Yanqing,
            ))) => {
                // MMonster_W2_Yanqing_00_RemoveOneMore: OnBeingBreak decrements even AICounter {2,4,6,8} by 1.
                if matches!(state.ai_flag, 2 | 4 | 6 | 8) {
                    state.ai_flag -= 1;
                }
                bs.had_enhanced = state.enhanced_state;
                state.enhanced_state = false;
                true
            }
            Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Boss(
                crate::battle::enemy::luofu::bosses::Ai::Kafka,
            )))
            | Some(EliteAiKind::Luofu(crate::battle::enemy::luofu::Ai::Boss(
                crate::battle::enemy::luofu::bosses::Ai::Xuanlu,
            ))) => true,
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::BossesA(
                crate::battle::enemy::penacony::bosses_a::Ai::DeathMeme,
            ))) => {
                // 3014020 忆域迷因「何物朝向死亡」: Break removes 锋锐悼词 & 白日西沉; preserves ai_flag and 夜幕将临.
                bs.had_enhanced = state.temp_damage_stacks > 0 || state.death_sunset_active;
                state.temp_damage_stacks = 0;
                state.temp_damage_per_stack_bp = 0;
                state.temp_damage_expires_after_turn = 0;
                state.death_sunset_active = false;
                state.death_sunset_stacks = 0;
                true
            }
            Some(EliteAiKind::DeathTomb) => true,
            Some(EliteAiKind::Penacony(crate::battle::enemy::penacony::Ai::BossesB(
                crate::battle::enemy::penacony::bosses_b::Ai::Sam,
            ))) => true,
            _ => false,
        }
    }
}
