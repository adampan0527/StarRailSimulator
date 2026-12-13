/** AI config parsing, classification, and skill sequence extraction for official enemies. */

import { check } from './sources.mjs';

const SPECIAL_SKILL_TAGS = new Set(['蓄力', '召唤', '锁定', '分摊', '其他']);

function stripTypePrefix(typeName) {
  return typeof typeName === 'string'
    ? typeName.replace(/^RPG\.GameCore\./, '')
    : '';
}

function collectNodeFeatures(node, state, bucket = 'task') {
  if (!node || typeof node !== 'object') return;
  if (Array.isArray(node)) {
    for (const item of node) collectNodeFeatures(item, state, bucket);
    return;
  }
  const type = stripTypePrefix(node.$type);
  if (type) {
    if (bucket === 'predicate') state.predicateTypes.add(type);
    else if (bucket === 'selector') state.selectorTypes.add(type);
    else state.taskTypes.add(type);
  }
  if (type === 'UseSkill' && node.SkillName) {
    state.skillsUsed.add(node.SkillName);
  }
  if (type === 'UseSequencedSkill') {
    state.usesSequencedSkill = true;
  }
  if (type === 'SelectAISkillTarget' || type === 'Retarget') {
    state.usesTargetSelector = true;
  }
  if (
    type === 'DefineDynamicValue' ||
    type === 'SetDynamicValue' ||
    type === 'SetDynamicValueByAddValue' ||
    type === 'SetDynamicValueByCharacterCount'
  ) {
    const key = node.DynamicKey?.Value ?? node.DynamicKey;
    if (typeof key === 'string' && key) state.mutatedDynamicKeys.add(key);
  }
  if (type === 'ByCompareDynamicValue') {
    const key = node.DynamicKey?.Value ?? node.DynamicKey;
    if (typeof key === 'string' && key) state.checkedDynamicKeys.add(key);
  }
  if (type === 'AddModifier' || type === 'RemoveModifier') {
    state.mutatesModifiers = true;
  }
  for (const [key, value] of Object.entries(node)) {
    if (key === 'Predicate' || key === 'PredicateList') {
      collectNodeFeatures(value, state, 'predicate');
    } else if (key === 'Selector' || key === 'SelectorList') {
      collectNodeFeatures(value, state, 'selector');
    } else {
      collectNodeFeatures(value, state, bucket);
    }
  }
}

export function parseAiConfig(aiJson) {
  const axisTypes = new Set();
  const predicateTypes = new Set();
  const selectorTypes = new Set();
  const taskTypes = new Set();
  const checkedDynamicKeys = new Set();
  const mutatedDynamicKeys = new Set();
  const decisions = [];

  for (const decision of aiJson.DecisionList ?? []) {
    const local = {
      predicateTypes: new Set(),
      selectorTypes: new Set(),
      taskTypes: new Set(),
      skillsUsed: new Set(),
      checkedDynamicKeys: new Set(),
      mutatedDynamicKeys: new Set(),
      usesSequencedSkill: false,
      usesTargetSelector: false,
      mutatesModifiers: false,
    };
    const axes = [];
    for (const axis of decision.ConsiderAxisList ?? []) {
      const axisType = stripTypePrefix(axis.$type);
      if (axisType) axisTypes.add(axisType);
      const axisSummary = { type: axisType };
      if (axis.SkillName) axisSummary.skillName = axis.SkillName;
      if (axis.CD !== undefined) axisSummary.cd = axis.CD;
      if (axis.InitialCD !== undefined) axisSummary.initialCd = axis.InitialCD;
      if (axis.Predicate) {
        const predState = {
          predicateTypes: new Set(),
          selectorTypes: new Set(),
          taskTypes: new Set(),
          skillsUsed: new Set(),
          checkedDynamicKeys: new Set(),
          mutatedDynamicKeys: new Set(),
          usesSequencedSkill: false,
          usesTargetSelector: false,
          mutatesModifiers: false,
        };
        collectNodeFeatures(axis.Predicate, predState, 'predicate');
        for (const item of predState.predicateTypes) {
          local.predicateTypes.add(item);
        }
        for (const item of predState.checkedDynamicKeys) {
          local.checkedDynamicKeys.add(item);
        }
        axisSummary.predicates = [...predState.predicateTypes].sort();
      }
      axes.push(axisSummary);
    }
    collectNodeFeatures(decision.RootTask, local, 'task');
    for (const item of local.predicateTypes) predicateTypes.add(item);
    for (const item of local.selectorTypes) selectorTypes.add(item);
    for (const item of local.taskTypes) taskTypes.add(item);
    for (const item of local.checkedDynamicKeys) checkedDynamicKeys.add(item);
    for (const item of local.mutatedDynamicKeys) mutatedDynamicKeys.add(item);
    decisions.push({
      name: decision.DecisionName ?? '',
      weight: decision.Weight?.Value ?? 1,
      axes,
      skillsUsed: local.usesSequencedSkill
        ? ['<sequence>']
        : [...local.skillsUsed].sort(),
      usesTargetSelector: local.usesTargetSelector,
      mutatesModifiers: local.mutatesModifiers,
      mutatedDynamicKeys: [...local.mutatedDynamicKeys].sort(),
    });
  }

  return {
    aiName: aiJson.AIName ?? '',
    variables: (aiJson.VariableList ?? []).map((variable) => ({
      name: variable.Name,
      type: stripTypePrefix(variable.$type),
      value: variable.Value,
    })),
    decisionCount: decisions.length,
    axisTypes: [...axisTypes].sort(),
    predicateTypes: [...predicateTypes].sort(),
    selectorTypes: [...selectorTypes].sort(),
    taskTypes: [...taskTypes].sort(),
    checkedDynamicKeys: [...checkedDynamicKeys].sort(),
    mutatedDynamicKeys: [...mutatedDynamicKeys].sort(),
    decisions,
  };
}

export function classifyEnemyAi({
  parsedAi,
  skillSequence,
  skills,
  summonIds,
}) {
  const axes = new Set(parsedAi.axisTypes);
  const predicates = new Set(parsedAi.predicateTypes);
  const tasks = new Set(parsedAi.taskTypes);
  const reasons = [];

  const isSingleSequenceDecision =
    parsedAi.decisionCount === 1 &&
    tasks.has('UseSequencedSkill') &&
    axes.size === 1 &&
    axes.has('ChoseSequencedSkillAxis');

  const activeSkills = skills.filter(
    (skill) => skill.skillTag !== '天赋' && skill.triggerKey !== '',
  );
  const knownTriggerKeys = new Set(
    skills.map((skill) => skill.triggerKey).filter(Boolean),
  );
  const hasThreatOrSpecialTag = activeSkills.some(
    (skill) => skill.isThreat || SPECIAL_SKILL_TAGS.has(skill.skillTag),
  );
  const hasSummons = summonIds.length > 0;
  const hasPhase = predicates.has('ByCompareMonsterPhase');
  const hasModifierLogic =
    predicates.has('ByIsContainModifier') ||
    predicates.has('ByCompareModifierValue') ||
    tasks.has('AddModifier') ||
    tasks.has('RemoveModifier');
  const hasTargetSelector =
    tasks.has('SelectAISkillTarget') || tasks.has('Retarget');
  const hasAdvancedPredicates = [
    'ByCheckCustomValueBool',
    'ByCompareBP',
    'ByContainBehaviorFlag',
    'ByCompareSkillUsageLimit',
    'ByCompareCharacterNumber',
    'ByCompareAliveEnemyNumber',
    'ByCompareTargetCount',
    'ByTargetAliveState',
    'ByRandomChance',
    'TargetSortByFormation',
    'TargetIndex',
  ].some((name) => predicates.has(name));
  const hasDynamicState =
    predicates.has('ByCompareDynamicValue') ||
    tasks.has('DefineDynamicValue') ||
    tasks.has('SetDynamicValue') ||
    tasks.has('SetDynamicValueByAddValue') ||
    tasks.has('SetDynamicValueByCharacterCount');
  const mutatedKeys = new Set(parsedAi.mutatedDynamicKeys);
  const hasExternalDynamicState = parsedAi.checkedDynamicKeys.some(
    (key) => !mutatedKeys.has(key),
  );
  const hasEmptyDecision =
    parsedAi.decisionCount === 0 ||
    parsedAi.decisions.some((decision) => decision.skillsUsed.length === 0);
  const hasUnmappedAiSkill = parsedAi.decisions.some((decision) =>
    decision.skillsUsed.some(
      (skillName) =>
        skillName !== '<sequence>' && !knownTriggerKeys.has(skillName),
    ),
  );

  if (isSingleSequenceDecision) {
    if (skillSequence.length === 0) {
      reasons.push('empty_sequence_ability_driven');
      return { tier: 'custom_mechanics', reasons };
    }
    const skillIds = new Set(skills.map((skill) => skill.id));
    check(
      skillSequence.every((id) => skillIds.has(id)),
      `skillSequence references unknown skill in ${parsedAi.aiName}`,
    );
    reasons.push('fixed_skill_sequence');
    if (hasThreatOrSpecialTag) reasons.push('contains_special_skill_tag');
    if (hasSummons) reasons.push('has_summon_ids');
    return {
      tier:
        hasThreatOrSpecialTag || hasSummons
          ? 'custom_mechanics'
          : 'sequence_only',
      reasons,
    };
  }

  if (hasEmptyDecision) reasons.push('empty_ai_decision_ability_driven');
  if (hasUnmappedAiSkill) reasons.push('unmapped_ai_skill');
  if (hasExternalDynamicState) reasons.push('external_dynamic_state');
  if (hasPhase) reasons.push('multi_phase');
  if (hasSummons) reasons.push('has_summon_ids');
  if (hasThreatOrSpecialTag) reasons.push('contains_special_skill_tag');
  if (hasModifierLogic) reasons.push('modifier_condition_or_mutation');
  if (hasTargetSelector) reasons.push('custom_target_selector');
  if (hasAdvancedPredicates) reasons.push('battle_state_predicates');
  if (hasDynamicState) reasons.push('dynamic_state_machine');
  if (axes.has('CheckSkillUsabilityAxis')) reasons.push('skill_cd_usability');

  if (
    !hasEmptyDecision &&
    !hasUnmappedAiSkill &&
    !hasExternalDynamicState &&
    !hasPhase &&
    !hasSummons &&
    !hasThreatOrSpecialTag &&
    !hasModifierLogic &&
    !hasTargetSelector &&
    !hasAdvancedPredicates
  ) {
    return { tier: 'generic_rules', reasons };
  }

  return { tier: 'custom_mechanics', reasons };
}

export function extractSkillSequence(monster, template) {
  const raw =
    monster.OverrideAISkillSequence?.length > 0
      ? monster.OverrideAISkillSequence
      : (template.AISkillSequence ?? []);
  return raw.map((entry) => {
    const values = Object.values(entry);
    check(
      values.length === 1 && Number.isInteger(values[0]),
      `unexpected AISkillSequence entry on monster ${monster.MonsterID}`,
    );
    return String(values[0]);
  });
}
