//! Official enemy kit definitions, generic skill selectors, and kit/skill builders.
//! Does not implement individual elite/boss AI branches or combat skill resolution.

mod init;

use crate::{
    BattleError,
    fixture::{Element, Stats},
    rng::Rng,
};

use super::{
    EliteAiKind, EnemyPassiveKind, EnemySkillAction, build_verified_elite_kit,
    catalog::{
        OfficialEnemyStats, RawEnemy, RawSkill, catalog, rank_tier_for, ratio_to_bp,
        resolve_enemy_stats, scaled_u32, supports_official_enemy,
    },
    runtime::{EnemyRuntimeState, EnemySelectContext},
    select_elite_skill,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OfficialEnemy {
    pub unit_id: String,
    pub enemy_id: String,
    pub level: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) struct EnemyDotSpec {
    pub element: Element,
    pub scale: EnemyDotScale,
    pub base_chance_bp: u32,
    pub turns: u32,
    pub max_stacks: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) struct EnemyCounterSpec {
    pub element: Element,
    pub multiplier_bp: u32,
    pub sp_hit_milli: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum EnemyDebuffKind {
    DefenseDown,
    Slow,
    Weaken,
    EffectResistanceDown,
    Vulnerability,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum EnemyDotScale {
    Attack(u16),
    TargetMaxHp(u16),
    TargetMaxHpCapped { hp_bp: u16, attack_cap_bp: u16 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::battle) enum EnemyOnHit {
    Debuff {
        kind: EnemyDebuffKind,
        base_chance_bp: u32,
        magnitude_bp: u32,
        turns: u32,
    },
    ActionDelay {
        base_chance_bp: u32,
        delay_bp: u16,
    },
    Dot {
        element: Element,
        scale: EnemyDotScale,
        base_chance_bp: u32,
        turns: u32,
    },
    WindShearStacks {
        stacks: u8,
        scale: EnemyDotScale,
        base_chance_bp: u32,
        turns: u32,
        max_stacks: u8,
    },
    Reverberation {
        base_chance_bp: u32,
        turns: u32,
        shake_delay_bp: u16,
    },
    Freeze {
        base_chance_bp: u32,
        damage_multiplier_bp: u16,
        turns: u32,
    },
    Entanglement {
        base_chance_bp: u32,
        delay_bp: u16,
        damage_multiplier_bp: u16,
    },
    Imprisonment {
        base_chance_bp: u32,
        delay_bp: u16,
        slow_bp: u32,
    },
    Terrified {
        base_chance_bp: u32,
    },
    Outrage {
        base_chance_bp: u32,
        turns: u32,
    },
    DetonateMark {
        base_chance_bp: u32,
        multiplier_bp: u32,
        charges: u8,
        turns: u32,
    },
    DeepFreeze {
        base_chance_bp: u32,
        slow_per_stack_bp: u16,
        ice_res_down_per_stack_bp: u16,
        max_stacks: u8,
    },
    StrongReverberation {
        base_chance_bp: u32,
        delay_bp: u16,
        turns: u32,
    },
}

#[derive(Clone, Debug)]
pub(in crate::battle) struct EnemySkillPlan {
    #[allow(dead_code)]
    pub id: String,
    pub action: EnemySkillAction,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[allow(dead_code)]
pub(in crate::battle) struct CooldownDecision {
    pub skill_index: usize,
    pub weight_bp: u32,
    pub initial_cd: u16,
    pub cd: u16,
}

#[derive(Clone, Debug)]
pub(in crate::battle) enum EnemyActionSelector {
    Sequence(Vec<usize>),
    #[allow(dead_code)]
    CooldownWeighted(Vec<CooldownDecision>),
    Elite(EliteAiKind),
}

#[derive(Clone, Debug)]
pub(in crate::battle) struct OfficialEnemyKit {
    #[allow(dead_code)]
    pub enemy_id: String,
    pub rank_tier: u8,
    pub max_toughness: u16,
    pub weakness: [bool; Element::COUNT],
    pub initial_delay_ratio_bp: u32,
    pub actions_per_turn: u8,
    pub starts_dormant: bool,
    pub prefers_team_target_lock: bool,
    pub summon_specs: Vec<String>,
    pub passive: EnemyPassiveKind,
    pub debuff_resist_bp: Vec<(String, u32)>,
    pub selector: EnemyActionSelector,
    pub skills: Vec<EnemySkillPlan>,
}

impl OfficialEnemyKit {
    pub fn max_boss_phases(&self) -> u8 {
        match self.selector {
            EnemyActionSelector::Elite(
                EliteAiKind::Penacony(super::penacony::Ai::BossesB(
                    super::penacony::bosses_b::Ai::Sunday,
                ))
                | EliteAiKind::Amphoreus(super::amphoreus::Ai::Aquila(
                    super::amphoreus::aquila::Ai::Aquila,
                ))
                | EliteAiKind::Amphoreus(super::amphoreus::Ai::BlackTideBosses(
                    super::amphoreus::black_tide_bosses::Ai::AntiCreatorCore,
                ))
                | EliteAiKind::Erxiang(super::erxiang::Ai::BossesB(
                    super::erxiang::bosses_b::Ai::Guiji,
                )),
            ) => 3,
            EnemyActionSelector::Elite(
                EliteAiKind::Penacony(super::penacony::Ai::BossesB(
                    super::penacony::bosses_b::Ai::SamSwarm,
                ))
                | EliteAiKind::Amphoreus(super::amphoreus::Ai::BlackTideBosses(
                    super::amphoreus::black_tide_bosses::Ai::IrontombPhantom,
                ))
                | EliteAiKind::Amphoreus(super::amphoreus::Ai::BlackTideBosses(
                    super::amphoreus::black_tide_bosses::Ai::Zandar,
                )),
            ) => 1,
            _ if self.enemy_id == "3024020" => 1,
            _ if self.rank_tier >= 3 => 2,
            _ => 1,
        }
    }

    pub fn select_next_skill(
        &self,
        state: &mut EnemyRuntimeState,
        ctx: EnemySelectContext,
        rng: &mut Rng,
    ) -> Option<usize> {
        match &self.selector {
            EnemyActionSelector::Sequence(sequence) => {
                if sequence.is_empty() {
                    return None;
                }
                let index = sequence[state.sequence_cursor % sequence.len()];
                state.sequence_cursor = state.sequence_cursor.wrapping_add(1);
                Some(index)
            }
            EnemyActionSelector::CooldownWeighted(decisions) => {
                if decisions.is_empty() {
                    return None;
                }
                if state.skill_cooldowns.len() != decisions.len() {
                    state.skill_cooldowns = decisions
                        .iter()
                        .map(|decision| decision.initial_cd)
                        .collect();
                }
                let chosen = decisions
                    .iter()
                    .enumerate()
                    .filter(|(slot, _)| state.skill_cooldowns[*slot] == 0)
                    .max_by(|(left_slot, left), (right_slot, right)| {
                        left.weight_bp
                            .cmp(&right.weight_bp)
                            .then_with(|| right_slot.cmp(left_slot))
                    })
                    .map(|(slot, _)| slot);
                for cd in &mut state.skill_cooldowns {
                    *cd = cd.saturating_sub(1);
                }
                let slot = chosen?;
                state.skill_cooldowns[slot] = decisions[slot].cd;
                Some(decisions[slot].skill_index)
            }
            EnemyActionSelector::Elite(kind) => select_elite_skill(*kind, state, ctx, rng),
        }
    }

    pub fn debuff_resist_for(&self, key: &str) -> u32 {
        self.debuff_resist_bp
            .iter()
            .find_map(|(entry_key, bp)| (entry_key == key).then_some(*bp))
            .unwrap_or(0)
    }
}

pub(super) struct EliteKitSpec {
    pub(super) selector: EnemyActionSelector,
    pub(super) actions_per_turn: u8,
    pub(super) summon_specs: Vec<String>,
    pub(super) passive: EnemyPassiveKind,
    pub(super) skills: Vec<EnemySkillPlan>,
}

pub(in crate::battle) fn build_official_enemy(
    enemy: &OfficialEnemy,
) -> Result<(OfficialEnemyKit, Stats), BattleError> {
    if !supports_official_enemy(&enemy.enemy_id) {
        return Err(BattleError::UnsupportedData(format!(
            "official enemy {}",
            enemy.enemy_id
        )));
    }
    let catalog = catalog()?;
    let raw = catalog
        .enemies
        .get(&enemy.enemy_id)
        .ok_or_else(|| BattleError::UnsupportedData(format!("enemy {}", enemy.enemy_id)))?;
    let resolved = resolve_enemy_stats(catalog, raw, enemy.level)?;
    let kit = build_verified_kit(raw, resolved)?;
    let stats = Stats {
        level: resolved.level,
        hp: resolved.hp,
        base_hp: resolved.hp,
        attack: resolved.attack,
        base_attack: resolved.attack,
        defense: resolved.defense,
        base_defense: resolved.defense,
        base_aggro: 100,
        base_speed_micros: resolved.speed_micros,
        flat_speed_micros: 0,
        resist_bp: resolved.resist_bp,
        crit_rate_bp: 0,
        crit_damage_bp: 0,
        element_damage_bp: [0; Element::COUNT],
        break_effect_bp: 0,
        effect_hit_rate_bp: resolved.effect_hit_rate_bp,
        effect_resistance_bp: resolved.effect_resistance_bp,
        energy_regeneration_bp: 0,
    };
    Ok((kit, stats))
}

fn build_verified_kit(
    raw: &RawEnemy,
    stats: OfficialEnemyStats,
) -> Result<OfficialEnemyKit, BattleError> {
    let mut debuff_resist_bp = Vec::with_capacity(raw.combat_stats.debuff_resist.len());
    for entry in &raw.combat_stats.debuff_resist {
        debuff_resist_bp.push((
            entry.key.clone(),
            ratio_to_bp(entry.value, "debuffResist", &raw.id)?,
        ));
    }
    let prefers_team_target_lock = matches!(
        raw.id.as_str(),
        "8011010" | "8011020" | "8012010" | "8012020" | "8012030"
    );
    let rank_tier = rank_tier_for(&raw.rank);
    let initial_delay_ratio_bp = if raw.id == "3012010" {
        0 // Monster_W3_TV_01_PassiveSkill: SetActionDelay(Caster, 0) at battle start
    } else {
        stats.initial_delay_ratio_bp
    };
    if let Some(elite) = build_verified_elite_kit(raw)? {
        return Ok(OfficialEnemyKit {
            enemy_id: raw.id.clone(),
            rank_tier,
            max_toughness: stats.max_toughness,
            weakness: stats.weaknesses,
            initial_delay_ratio_bp,
            actions_per_turn: elite.actions_per_turn,
            starts_dormant: false,
            prefers_team_target_lock,
            summon_specs: elite.summon_specs,
            passive: elite.passive,
            debuff_resist_bp,
            selector: elite.selector,
            skills: elite.skills,
        });
    }

    let mut skills = Vec::with_capacity(raw.skills.len());
    for skill in &raw.skills {
        let action = resolve_verified_skill(&raw.id, skill)?;
        skills.push(EnemySkillPlan {
            id: skill.id.clone(),
            action,
        });
    }
    let mut sequence = Vec::with_capacity(raw.skill_sequence.len());
    for skill_id in &raw.skill_sequence {
        let position = skills
            .iter()
            .position(|skill| &skill.id == skill_id)
            .ok_or_else(|| {
                BattleError::InvalidInput(format!(
                    "enemy {} sequence references unknown skill {skill_id}",
                    raw.id
                ))
            })?;
        sequence.push(position);
    }
    if sequence.is_empty() {
        return Err(BattleError::UnsupportedData(format!(
            "enemy {} has empty skill sequence",
            raw.id
        )));
    }
    Ok(OfficialEnemyKit {
        enemy_id: raw.id.clone(),
        rank_tier,
        max_toughness: stats.max_toughness,
        weakness: stats.weaknesses,
        initial_delay_ratio_bp: stats.initial_delay_ratio_bp,
        actions_per_turn: 1,
        starts_dormant: false,
        prefers_team_target_lock,
        summon_specs: Vec::new(),
        passive: EnemyPassiveKind::None,
        debuff_resist_bp,
        selector: EnemyActionSelector::Sequence(sequence),
        skills,
    })
}

pub(super) fn resolve_verified_skill(
    enemy_id: &str,
    skill: &RawSkill,
) -> Result<EnemySkillAction, BattleError> {
    if let Some(action) = resolve_verified_basic_skill(enemy_id, skill)? {
        return Ok(action);
    }
    resolve_verified_status_skill(enemy_id, skill)
}

fn raw_param(enemy_id: &str, skill: &RawSkill, idx: usize) -> Result<f64, BattleError> {
    skill.params.get(idx).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!(
            "enemy {enemy_id} skill {} missing param[{idx}]",
            skill.id
        ))
    })
}

fn raw_sp_milli(enemy_id: &str, skill: &RawSkill) -> Result<u32, BattleError> {
    let base = skill.sp_hit_base.ok_or_else(|| {
        BattleError::InvalidInput(format!(
            "enemy {enemy_id} skill {} missing spHitBase",
            skill.id
        ))
    })?;
    scaled_u32(base * 1_000.0, "spHitBase", enemy_id)
}

fn raw_param_bp(enemy_id: &str, skill: &RawSkill, idx: usize) -> Result<u32, BattleError> {
    ratio_to_bp(raw_param(enemy_id, skill, idx)?, "skillParam", enemy_id)
}

fn raw_param_u16_bp(enemy_id: &str, skill: &RawSkill, idx: usize) -> Result<u16, BattleError> {
    u16::try_from(raw_param_bp(enemy_id, skill, idx)?).map_err(|_| {
        BattleError::InvalidInput(format!(
            "enemy {enemy_id} skill {} param[{idx}] overflow",
            skill.id
        ))
    })
}

fn raw_param_turns(enemy_id: &str, skill: &RawSkill, idx: usize) -> Result<u32, BattleError> {
    scaled_u32(raw_param(enemy_id, skill, idx)?, "turns", enemy_id)
}

fn resolve_verified_basic_skill(
    enemy_id: &str,
    skill: &RawSkill,
) -> Result<Option<EnemySkillAction>, BattleError> {
    let single = |element: Element, on_hit: Option<EnemyOnHit>| {
        Ok(Some(EnemySkillAction::SingleAttack {
            element,
            multiplier_bp: raw_param_bp(enemy_id, skill, 0)?,
            sp_hit_milli: raw_sp_milli(enemy_id, skill)?,
            on_hit,
        }))
    };
    match (enemy_id, skill.id.as_str()) {
        ("8001010", "800101001") => single(Element::Fire, None),
        ("8001020", "800102001") => single(Element::Ice, None),
        ("1012010", "101201001") => single(Element::Physical, None),
        ("8011010", "801101001") => single(Element::Quantum, None),
        ("8011020", "801102001") => single(Element::Imaginary, None),
        ("1012010", "101201002") => Ok(Some(EnemySkillAction::HealAllEnemies {
            max_hp_ratio_bp: raw_param_bp(enemy_id, skill, 0)?,
        })),
        ("1012030", "101203001") => Ok(Some(EnemySkillAction::SelfBarrierAndSingleAttack {
            element: Element::Physical,
            multiplier_bp: raw_param_bp(enemy_id, skill, 0)?,
            sp_hit_milli: raw_sp_milli(enemy_id, skill)?,
        })),
        ("2022060", "202206001") => {
            let total_hits = scaled_u32(raw_param(enemy_id, skill, 1)?, "bounceHits", enemy_id)?;
            let bounce_count = u8::try_from(total_hits.saturating_sub(1)).map_err(|_| {
                BattleError::InvalidInput(format!("enemy {enemy_id} invalid bounce count"))
            })?;
            let primary_sp = raw_sp_milli(enemy_id, skill)?;
            let multiplier_bp = raw_param_bp(enemy_id, skill, 0)?;
            Ok(Some(EnemySkillAction::BounceAttack {
                element: Element::Thunder,
                primary_multiplier_bp: multiplier_bp,
                primary_sp_hit_milli: primary_sp,
                bounce_count,
                bounce_multiplier_bp: multiplier_bp,
                bounce_sp_hit_milli: primary_sp / 5,
                on_hit: None,
            }))
        }
        _ => Ok(None),
    }
}

fn resolve_verified_status_skill(
    enemy_id: &str,
    skill: &RawSkill,
) -> Result<EnemySkillAction, BattleError> {
    let single = |element: Element, on_hit: EnemyOnHit| {
        Ok(EnemySkillAction::SingleAttack {
            element,
            multiplier_bp: raw_param_bp(enemy_id, skill, 0)?,
            sp_hit_milli: raw_sp_milli(enemy_id, skill)?,
            on_hit: Some(on_hit),
        })
    };
    match (enemy_id, skill.id.as_str()) {
        ("1002040", "100204001") => single(
            Element::Physical,
            EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::DefenseDown,
                base_chance_bp: 10_000,
                magnitude_bp: raw_param_bp(enemy_id, skill, 1)?,
                turns: raw_param_turns(enemy_id, skill, 2)?,
            },
        ),
        ("1002050", "100205001") => single(
            Element::Physical,
            EnemyOnHit::Dot {
                element: Element::Physical,
                scale: EnemyDotScale::TargetMaxHp(raw_param_u16_bp(enemy_id, skill, 2)?),
                base_chance_bp: raw_param_bp(enemy_id, skill, 1)?,
                turns: raw_param_turns(enemy_id, skill, 3)?,
            },
        ),
        ("1022010", "102201001") => single(
            Element::Ice,
            EnemyOnHit::ActionDelay {
                base_chance_bp: 10_000,
                delay_bp: raw_param_u16_bp(enemy_id, skill, 1)?,
            },
        ),
        ("1022020", "102202001") => single(
            Element::Fire,
            EnemyOnHit::Dot {
                element: Element::Fire,
                scale: EnemyDotScale::Attack(raw_param_u16_bp(enemy_id, skill, 3)?),
                base_chance_bp: raw_param_bp(enemy_id, skill, 1)?,
                turns: raw_param_turns(enemy_id, skill, 2)?,
            },
        ),
        ("2002030", "200203001") => single(
            Element::Physical,
            EnemyOnHit::Reverberation {
                base_chance_bp: raw_param_bp(enemy_id, skill, 1)?,
                turns: raw_param_turns(enemy_id, skill, 2)?,
                shake_delay_bp: 0,
            },
        ),
        ("2011010", "201101001") => single(
            Element::Fire,
            EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::Weaken,
                base_chance_bp: raw_param_bp(enemy_id, skill, 1)?,
                magnitude_bp: raw_param_bp(enemy_id, skill, 2)?,
                turns: raw_param_turns(enemy_id, skill, 3)?,
            },
        ),
        ("2011020", "201102001") => single(
            Element::Imaginary,
            EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::Slow,
                base_chance_bp: raw_param_bp(enemy_id, skill, 1)?,
                magnitude_bp: raw_param_bp(enemy_id, skill, 2)?,
                turns: raw_param_turns(enemy_id, skill, 3)?,
            },
        ),
        ("8001040", "800104001") => single(
            Element::Thunder,
            EnemyOnHit::Dot {
                element: Element::Thunder,
                scale: EnemyDotScale::Attack(raw_param_u16_bp(enemy_id, skill, 3)?),
                base_chance_bp: raw_param_bp(enemy_id, skill, 1)?,
                turns: raw_param_turns(enemy_id, skill, 2)?,
            },
        ),
        ("8001050", "800105001") => single(
            Element::Wind,
            EnemyOnHit::Dot {
                element: Element::Wind,
                scale: EnemyDotScale::Attack(raw_param_u16_bp(enemy_id, skill, 3)?),
                base_chance_bp: raw_param_bp(enemy_id, skill, 1)?,
                turns: raw_param_turns(enemy_id, skill, 2)?,
            },
        ),
        ("3001010", "300101001") => single(
            Element::Physical,
            EnemyOnHit::Debuff {
                kind: EnemyDebuffKind::EffectResistanceDown,
                base_chance_bp: 10_000,
                magnitude_bp: raw_param_bp(enemy_id, skill, 1)?,
                turns: raw_param_turns(enemy_id, skill, 2)?,
            },
        ),
        ("3011010", "301101001") => single(
            Element::Quantum,
            EnemyOnHit::ActionDelay {
                base_chance_bp: 10_000,
                delay_bp: raw_param_u16_bp(enemy_id, skill, 1)?,
            },
        ),
        _ => Err(BattleError::UnsupportedData(format!(
            "enemy {enemy_id} skill {}",
            skill.id
        ))),
    }
}

pub(super) fn find_skill<'a>(
    raw: &'a RawEnemy,
    skill_id: &str,
) -> Result<&'a RawSkill, BattleError> {
    raw.skills
        .iter()
        .find(|skill| skill.id == skill_id)
        .ok_or_else(|| {
            BattleError::InvalidInput(format!("enemy {} missing skill {skill_id}", raw.id))
        })
}

pub(super) fn param_bp(raw: &RawEnemy, skill: &RawSkill, idx: usize) -> Result<u32, BattleError> {
    let value = skill.params.get(idx).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!(
            "enemy {} skill {} missing param[{idx}]",
            raw.id, skill.id
        ))
    })?;
    ratio_to_bp(value, "skillParam", &raw.id)
}

#[allow(dead_code)]
pub(super) fn param_u32(raw: &RawEnemy, skill: &RawSkill, idx: usize) -> Result<u32, BattleError> {
    let value = skill.params.get(idx).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!(
            "enemy {} skill {} missing param[{idx}]",
            raw.id, skill.id
        ))
    })?;
    scaled_u32(value, "skillParam", &raw.id)
}

pub(super) fn param_u16_bp(
    raw: &RawEnemy,
    skill: &RawSkill,
    idx: usize,
) -> Result<u16, BattleError> {
    u16::try_from(param_bp(raw, skill, idx)?).map_err(|_| {
        BattleError::InvalidInput(format!(
            "enemy {} skill {} param[{idx}] overflow",
            raw.id, skill.id
        ))
    })
}

pub(super) fn param_turns(
    raw: &RawEnemy,
    skill: &RawSkill,
    idx: usize,
) -> Result<u32, BattleError> {
    let value = skill.params.get(idx).copied().ok_or_else(|| {
        BattleError::InvalidInput(format!(
            "enemy {} skill {} missing param[{idx}]",
            raw.id, skill.id
        ))
    })?;
    scaled_u32(value, "turns", &raw.id)
}

pub(super) fn sp_milli(raw: &RawEnemy, skill: &RawSkill) -> Result<u32, BattleError> {
    let base = skill.sp_hit_base.ok_or_else(|| {
        BattleError::InvalidInput(format!(
            "enemy {} skill {} missing spHitBase",
            raw.id, skill.id
        ))
    })?;
    scaled_u32(base * 1_000.0, "spHitBase", &raw.id)
}

#[cfg(test)]
mod tests;
