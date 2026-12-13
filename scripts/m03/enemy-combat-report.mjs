/** Summary statistics, compact catalog stripping, and audit Markdown formatting for enemy combat data. */

export function summarizeCatalog(enemies, monsterStatuses) {
  const byTier = { sequence_only: 0, generic_rules: 0, custom_mechanics: 0 };
  const byTierAndRank = {
    sequence_only: {},
    generic_rules: {},
    custom_mechanics: {},
  };
  const reasonCounts = new Map();
  const targetTypeCounts = new Map();
  let totalSkills = 0;
  let skillsWithSpHitBase = 0;
  let skillsWithoutCharTrigger = 0;
  let sequenceOnlyPure = 0;
  let sequenceOnlyWithPassive = 0;

  for (const enemy of enemies) {
    byTier[enemy.tier] += 1;
    byTierAndRank[enemy.tier][enemy.rank] =
      (byTierAndRank[enemy.tier][enemy.rank] ?? 0) + 1;
    if (enemy.tier === 'sequence_only') {
      if (enemy.hasPassiveTalent) sequenceOnlyWithPassive += 1;
      else sequenceOnlyPure += 1;
    }
    for (const reason of enemy.classificationReasons) {
      reasonCounts.set(reason, (reasonCounts.get(reason) ?? 0) + 1);
    }
    for (const skill of enemy.skills) {
      totalSkills += 1;
      if (skill.spHitBase !== null) skillsWithSpHitBase += 1;
      if (skill.targetType === null) skillsWithoutCharTrigger += 1;
      else {
        targetTypeCounts.set(
          skill.targetType,
          (targetTypeCounts.get(skill.targetType) ?? 0) + 1,
        );
      }
    }
  }

  return {
    enemyCount: enemies.length,
    distinctAiPaths: new Set(enemies.map((enemy) => enemy.aiPath)).size,
    distinctCharConfigs: new Set(enemies.map((enemy) => enemy.jsonConfig)).size,
    totalSkills,
    skillsWithSpHitBase,
    skillsWithoutCharTrigger,
    statusConfigCount: monsterStatuses.length,
    byTier,
    byTierAndRank,
    sequenceOnlyPure,
    sequenceOnlyWithPassive,
    reasonCounts: Object.fromEntries(
      [...reasonCounts.entries()].sort((a, b) => b[1] - a[1]),
    ),
    targetTypeCounts: Object.fromEntries(
      [...targetTypeCounts.entries()].sort((a, b) => b[1] - a[1]),
    ),
  };
}

export function stripDescriptionsForCompactCatalog(catalog) {
  return {
    ...catalog,
    enemies: catalog.enemies.map(({ skills, ...rest }) => ({
      ...rest,
      skills: skills.map(({ desc, ...skillRest }) => {
        void desc;
        return skillRest;
      }),
    })),
  };
}

export function formatAuditMarkdown(catalog) {
  const { summary, enemies } = catalog;
  const seqEnemies = enemies.filter((enemy) => enemy.tier === 'sequence_only');
  const genericEnemies = enemies.filter(
    (enemy) => enemy.tier === 'generic_rules',
  );
  const customEnemies = enemies.filter(
    (enemy) => enemy.tier === 'custom_mechanics',
  );

  const lines = [
    '# 4.7.0 敌方静态技能与 AI 决策归类审计',
    '',
    `数据基线：\`DimbreathBot/TurnBasedGameData\` 修订 \`${catalog.revision}\`（国服 4.7.0），与 [enemy-preview.json](../src/team/enemy-preview.json) 严格 1:1 对齐，共覆盖 **${summary.enemyCount}** 个高难实体战斗单位。所有 275 份上游源文件均通过 [enemy-ai-lock.json](../scripts/m03/enemy-ai-lock.json) 的 SHA-256 校验，可完全离线重建。`,
    '',
    '## 总体统计',
    '',
    '| 指标 | 数值 |',
    '| --- | --- |',
    `| 高难可选敌方单位 | ${summary.enemyCount} |`,
    `| 独立 ConfigAI 决策文件 | ${summary.distinctAiPaths} |`,
    `| 独立 ConfigCharacter 角色配置文件 | ${summary.distinctCharConfigs} |`,
    `| 已解析技能条目（MonsterSkillConfig） | ${summary.totalSkills}（含受击回能 \`SPHitBase\`：${summary.skillsWithSpHitBase} 条；纯被动/未绑定触发键：${summary.skillsWithoutCharTrigger} 条） |`,
    `| 上游状态定义（MonsterStatusConfig） | ${summary.statusConfigCount} |`,
    '',
    '## 实现层级归类（供第二步与第三步排期）',
    '',
    '| 层级 | 数量 | 构成 | 落地策略 |',
    '| --- | --- | --- | --- |',
    `| \`sequence_only\`（纯固定序列） | ${summary.byTier.sequence_only} | 普通 ${summary.byTierAndRank.sequence_only['普通'] ?? 0}（无被动白板 ${summary.sequenceOnlyPure}、含被动天赋 ${summary.sequenceOnlyWithPassive}） | 第二步通用执行器直接数据驱动：按 \`skillSequence\` 循环施放；含被动天赋单位另行标记被动钩子 |`,
    `| \`generic_rules\`（通用周期/CD 规则） | ${summary.byTier.generic_rules} | 普通 ${summary.byTierAndRank.generic_rules['普通'] ?? 0}、精英 ${summary.byTierAndRank.generic_rules['精英'] ?? 0}、首领 ${summary.byTierAndRank.generic_rules['首领'] ?? 0} | 第二步通用执行器直接数据驱动：支持 \`AI_CD\`/\`AI_ICD\` 与自洽局部周期变量 |`,
    `| \`custom_mechanics\`（专属机制） | ${summary.byTier.custom_mechanics} | 首领 ${summary.byTierAndRank.custom_mechanics['首领'] ?? 0}、精英 ${summary.byTierAndRank.custom_mechanics['精英'] ?? 0}、普通 ${summary.byTierAndRank.custom_mechanics['普通'] ?? 0} | 第三步按高难出场优先级逐个建立独立 Rust 机制模块并补逐行动回归 |`,
    '',
    '### 特征命中统计',
    '',
    '| 分类特征 | 命中单位数 |',
    '| --- | --- |',
    ...Object.entries(summary.reasonCounts).map(
      ([reason, count]) => `| \`${reason}\` | ${count} |`,
    ),
    '',
    '### 技能目标类型分布（来自 `ConfigCharacter`）',
    '',
    '| `TargetType` | 技能数 |',
    '| --- | --- |',
    ...Object.entries(summary.targetTypeCounts).map(
      ([targetType, count]) => `| \`${targetType}\` | ${count} |`,
    ),
    '',
    '## 第二步可直接数据驱动的单位清单',
    '',
    `### 1. \`sequence_only\`（${seqEnemies.length} 个）`,
    '',
    '| ID | 名称 | 星球 | 序列长度 | 含被动 | 技能列表（触发键 / 目标 / 受击回能） |',
    '| --- | --- | --- | --- | --- | --- |',
    ...seqEnemies.map((enemy) => {
      const skillText = enemy.skills
        .map(
          (skill) =>
            `${skill.name || skill.id}(${skill.triggerKey || '-'}/${skill.targetType ?? '-'}/回能${skill.spHitBase ?? 0})`,
        )
        .join('、');
      return `| \`${enemy.id}\` | ${enemy.name} | ${enemy.planet} | ${enemy.skillSequence.length} | ${enemy.hasPassiveTalent ? '是' : '否'} | ${skillText} |`;
    }),
    '',
    `### 2. \`generic_rules\`（${genericEnemies.length} 个）`,
    '',
    '| ID | 名称 | 分级 | 星球 | 决策数 | 特征 |',
    '| --- | --- | --- | --- | --- | --- |',
    ...genericEnemies.map(
      (enemy) =>
        `| \`${enemy.id}\` | ${enemy.name} | ${enemy.rank} | ${enemy.planet} | ${enemy.ai.decisionCount} | ${enemy.classificationReasons.map((reason) => `\`${reason}\``).join('、')} |`,
    ),
    '',
    `## 第三步需专属机制模块的单位概览（${customEnemies.length} 个）`,
    '',
    '| 分级 | 数量 | 代表单位（前 6 个） |',
    '| --- | --- | --- |',
    ...['首领', '精英', '普通'].map((rank) => {
      const group = customEnemies.filter((enemy) => enemy.rank === rank);
      const sample = group
        .slice(0, 6)
        .map((enemy) => `${enemy.name}(\`${enemy.id}\`)`)
        .join('、');
      return `| ${rank} | ${group.length} | ${sample} |`;
    }),
    '',
    '## 显式标记的待补全项',
    '',
    '遵循 [模拟与游戏数据规范](simulation-standards.md)，本阶段不以零值或估算值静默补齐以下两类数据，均在导出结构的 `unresolved` 字段显式声明，留待第二步/第三步按 `Config/ConfigAbility/Monster/*.json` 与实测对照补齐：',
    '',
    '- **多段攻击分拆与精确倍率公式**：`MonsterSkillConfig.ParamList` 已完整导出，但部分技能的单段倍率分配与 `SPHitRatio` 需从对应 `ConfigAbility/Monster/*.json` 的 `DamageByAttackProperty` 核对。',
    '- **敌方异常状态的基础概率、持续回合与驱散规则**：状态字典已锁定 `MonsterStatusConfig.json`，具体挂钩时机与数值需在对应敌人规则接入时逐项核对。',
    '',
  ];
  return lines.join('\n');
}
