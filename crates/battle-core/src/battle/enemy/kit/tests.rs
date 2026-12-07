//! Unit tests for generic official enemy action selectors.

use super::*;

#[test]
fn cooldown_weighted_selector_respects_initial_cd_cd_and_weight_priority() {
    let kit = OfficialEnemyKit {
        enemy_id: "test.cd".into(),
        rank_tier: 1,
        max_toughness: 20,
        weakness: [false; Element::COUNT],
        initial_delay_ratio_bp: 10_000,
        actions_per_turn: 1,
        starts_dormant: false,
        prefers_team_target_lock: false,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        debuff_resist_bp: Vec::new(),
        selector: EnemyActionSelector::CooldownWeighted(vec![
            CooldownDecision {
                skill_index: 0,
                weight_bp: 8_000,
                initial_cd: 0,
                cd: 0,
            },
            CooldownDecision {
                skill_index: 1,
                weight_bp: 10_000,
                initial_cd: 1,
                cd: 2,
            },
        ]),
        skills: vec![
            EnemySkillPlan {
                id: "s1".into(),
                action: EnemySkillAction::SingleAttack {
                    element: Element::Physical,
                    multiplier_bp: 10_000,
                    sp_hit_milli: 10_000,
                    on_hit: None,
                },
            },
            EnemySkillPlan {
                id: "s2".into(),
                action: EnemySkillAction::HealAllEnemies {
                    max_hp_ratio_bp: 2_500,
                },
            },
        ],
    };
    let ctx = EnemySelectContext {
        living_teammates: 0,
        living_allies: 4,
        living_own_summons: 0,
        has_more_actions: false,
        skill_points: 3,
        has_active_edict: false,
        any_ally_has_dot: false,
        has_vagrant_inspire_target: false,
        has_unsupported_teammate: false,
        has_unmarked_party_target: false,
        any_ally_team_locked: false,
        has_vanity_possess_target: false,
        has_loyal_guard_target: false,
        living_dark_team_count: 1,
        living_dark_team_stealth_count: 0,
        living_mirage_children: 0,
        any_mirage_command_active: false,
        any_mirage_command_cd: false,
        has_scholar_preach_target: false,
        has_harpy_fast_action_target: false,
        any_ally_corroded: false,
        any_enemy_deadlock: false,
        any_rock_rebel_charging: false,
        has_eater_devour_target: false,
        has_left_three_ally: true,
        has_right_three_ally: true,
        any_ally_captured_by_svarog: false,
        svarog_summoner_disabled: false,
        xuanlu_twig_counts: [0; 4],
        xuanlu_boss_has_atk_buff: false,
        living_swarm_teammates: 0,
        sunday_active_echoes: 0,
        has_unsoulfreed_statue: false,
        aventurine_has_gamble_losers: false,
        evil_lotus_any_ally_happy_or_puppet: false,
        as_cocolia_any_ally_frozen: false,
        as_cocolia_living_ice_edges: 0,
    };
    let mut rng = Rng::new(1);
    let mut state = kit.init_runtime_state();
    assert_eq!(state.skill_cooldowns, vec![0, 1]);
    // Turn 1: skill 1 on initial_cd=1 -> selects skill 0, decrements skill 1 cd to 0.
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
    // Turn 2: both ready, skill 1 has higher weight -> selects skill 1, sets its cd to 2.
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(1));
    // Turn 3: skill 1 cd=2 -> selects skill 0, decrements skill 1 cd to 1.
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
    // Turn 4: skill 1 cd=1 -> selects skill 0, decrements skill 1 cd to 0.
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
    // Turn 5: skill 1 ready again -> selects skill 1.
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(1));
}

#[test]
fn sequence_selector_cycles_deterministically() {
    let kit = OfficialEnemyKit {
        enemy_id: "test.seq".into(),
        rank_tier: 1,
        max_toughness: 10,
        weakness: [false; Element::COUNT],
        initial_delay_ratio_bp: 10_000,
        actions_per_turn: 1,
        starts_dormant: false,
        prefers_team_target_lock: false,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        debuff_resist_bp: vec![("STAT_DOT_Burn".into(), 10_000)],
        selector: EnemyActionSelector::Sequence(vec![0, 1]),
        skills: Vec::new(),
    };
    let ctx = EnemySelectContext {
        living_teammates: 0,
        living_allies: 4,
        living_own_summons: 0,
        has_more_actions: false,
        skill_points: 3,
        has_active_edict: false,
        any_ally_has_dot: false,
        has_vagrant_inspire_target: false,
        has_unsupported_teammate: false,
        has_unmarked_party_target: false,
        any_ally_team_locked: false,
        has_vanity_possess_target: false,
        has_loyal_guard_target: false,
        living_dark_team_count: 1,
        living_dark_team_stealth_count: 0,
        living_mirage_children: 0,
        any_mirage_command_active: false,
        any_mirage_command_cd: false,
        has_scholar_preach_target: false,
        has_harpy_fast_action_target: false,
        any_ally_corroded: false,
        any_enemy_deadlock: false,
        any_rock_rebel_charging: false,
        has_eater_devour_target: false,
        has_left_three_ally: true,
        has_right_three_ally: true,
        any_ally_captured_by_svarog: false,
        svarog_summoner_disabled: false,
        xuanlu_twig_counts: [0; 4],
        xuanlu_boss_has_atk_buff: false,
        living_swarm_teammates: 0,
        sunday_active_echoes: 0,
        has_unsoulfreed_statue: false,
        aventurine_has_gamble_losers: false,
        evil_lotus_any_ally_happy_or_puppet: false,
        as_cocolia_any_ally_frozen: false,
        as_cocolia_living_ice_edges: 0,
    };
    let mut rng = Rng::new(1);
    let mut state = kit.init_runtime_state();
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(1));
    assert_eq!(kit.select_next_skill(&mut state, ctx, &mut rng), Some(0));
    assert_eq!(kit.debuff_resist_for("STAT_DOT_Burn"), 10_000);
    assert_eq!(kit.debuff_resist_for("STAT_DOT_Bleed"), 0);
}
