import { createHash } from 'node:crypto';
import console from 'node:console';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import process from 'node:process';
import { fileURLToPath, URL } from 'node:url';
import { format, resolveConfig } from 'prettier';
import { localFilePath, readEnemyAiLock } from './download-enemy-ai.mjs';
import { PLANETS, selectableEnemies } from './selectable-enemies.mjs';
import {
  classifyEnemyAi,
  extractSkillSequence,
  parseAiConfig,
} from './enemy-combat-ai.mjs';
export { classifyEnemyAi, parseAiConfig };
import {
  formatAuditMarkdown,
  stripDescriptionsForCompactCatalog,
  summarizeCatalog,
} from './enemy-combat-report.mjs';
import { check, index, lookup, readLock, sha256 } from './sources.mjs';

const REVISION = 'dad9155eb00fdeda31fb8456507c53590d49071f';
const BLOBS = {
  MonsterConfig: 'b689baa89165368a8af239f179959147ace62827',
  MonsterTemplateConfig: '894de1554a58f444cf3fe3b4c3f6e9c46828f5db',
  HardLevelGroup: 'a5efd001f26d23f5fb46617039d9d5cdbb9a5b91',
  EliteGroup: '3649b66b64eae47f7d49900377c42f09d99f93e7',
  StageConfig: '2e1c9d6ce95988e680d7900a111e703f658c82d1',
  StageConfigLD: '27a5e3e955aa2a17d0e6ba96662ceca59149806d',
  StageInfiniteMonsterGroup: '9afc7e55aece474d942a4ce32de4149bf5c6ab2c',
};
const RANKS = {
  Minion: '普通',
  MinionLv2: '普通',
  Elite: '精英',
  LittleBoss: '首领',
  BigBoss: '首领',
};
const ELEMENTS = [
  'physical',
  'fire',
  'ice',
  'thunder',
  'wind',
  'quantum',
  'imaginary',
];

function speedOffset(template, monster) {
  const templateOffset = template.SpeedModifyValue?.Value;
  const variantOffset = monster.SpeedModifyValue?.Value;
  if (templateOffset !== undefined && variantOffset !== undefined) return null;
  return variantOffset ?? templateOffset ?? 0;
}

function parseJsonPreservingHashes(text) {
  return JSON.parse(text, (key, value, context) =>
    key === 'Hash' && typeof value === 'number' ? context.source : value,
  );
}

function cleanText(text) {
  if (!text) return '';
  return text.replaceAll(/<\/?unbreak>/g, '').trim();
}

function buildResistances(monster) {
  const map = Object.fromEntries(ELEMENTS.map((element) => [element, 0]));
  for (const entry of monster.DamageTypeResistance ?? []) {
    const element = entry.DamageType?.toLowerCase();
    check(
      ELEMENTS.includes(element),
      `unknown damage resistance element ${entry.DamageType} on ${monster.MonsterID}`,
    );
    map[element] = Number((entry.Value?.Value ?? 0).toFixed(6));
  }
  return map;
}

function buildDebuffResist(monster) {
  return (monster.DebuffResist ?? [])
    .map((entry) => ({
      key: entry.Key,
      value: Number((entry.Value?.Value ?? 0).toFixed(6)),
    }))
    .sort((a, b) => a.key.localeCompare(b.key));
}

function resolveOverrideParams(monster) {
  const overrides = new Map();
  for (const entry of monster.OverrideSkillParams ?? []) {
    if (entry.SkillID !== undefined && Array.isArray(entry.ParamList)) {
      overrides.set(
        String(entry.SkillID),
        entry.ParamList.map((item) => item.Value),
      );
    }
  }
  return overrides;
}

export function buildEnemyCombatCatalog({
  tables,
  textMap,
  monsterSkills,
  monsterStatuses,
  aiConfigs,
  charConfigs,
}) {
  const monsters = index(tables.MonsterConfig, 'MonsterID', 'MonsterConfig');
  const templates = index(
    tables.MonsterTemplateConfig,
    'MonsterTemplateID',
    'MonsterTemplateConfig',
  );
  const eliteGroups = index(tables.EliteGroup, 'EliteGroup', 'EliteGroup');
  const skillById = index(monsterSkills, 'SkillID', 'MonsterSkillConfig');
  const selected = selectableEnemies(tables, monsters, templates, textMap);

  const enemies = selected.map(
    ({ monster, template, name, planet, variant, sourceIds }) => {
      const id = String(monster.MonsterID);
      const templateId = String(monster.MonsterTemplateID);
      const elite = lookup(eliteGroups, monster.EliteGroup, 'EliteGroup');
      const aiPath = monster.OverrideAIPath || template.AIPath;
      const charPath = template.JsonConfig;
      const aiJson = lookup(aiConfigs, aiPath, 'ConfigAI');
      const charJson = lookup(charConfigs, charPath, 'ConfigCharacter');
      const charSkillsByName = new Map(
        (charJson.SkillList ?? []).map((skill) => [skill.Name, skill]),
      );
      const overrideParams = resolveOverrideParams(monster);

      const skills = (monster.SkillList ?? []).map((rawSkillId) => {
        const skillId = String(rawSkillId);
        const row = lookup(skillById, skillId, 'MonsterSkillConfig');
        const triggerKey = row.SkillTriggerKey ?? '';
        const charSkill = triggerKey
          ? (charSkillsByName.get(triggerKey) ?? null)
          : null;
        const params =
          overrideParams.get(skillId) ??
          (row.ParamList ?? []).map((item) => item.Value);
        return {
          id: skillId,
          name: cleanText(textMap[row.SkillName?.Hash]),
          triggerKey,
          skillTag: cleanText(textMap[row.SkillTag?.Hash]),
          skillTypeDesc: cleanText(textMap[row.SkillTypeDesc?.Hash]),
          damageType: row.DamageType ? row.DamageType.toLowerCase() : null,
          attackType: row.AttackType ?? null,
          targetType: charSkill?.TargetInfo?.TargetType ?? null,
          useType: charSkill?.UseType ?? null,
          entryAbility: charSkill?.EntryAbility ?? null,
          spHitBase: row.SPHitBase?.Value ?? null,
          delayRatio: row.DelayRatio?.Value ?? 1,
          aiCd: row.AI_CD ?? null,
          aiIcd: row.AI_ICD ?? null,
          isThreat: Boolean(row.IsThreat),
          phaseList: row.PhaseList ?? [],
          params,
          desc: cleanText(textMap[row.SkillDesc?.Hash]),
        };
      });

      const skillSequence = extractSkillSequence(monster, template);
      const summonIds = (monster.SummonIDList ?? []).map(String);
      const parsedAi = parseAiConfig(aiJson);
      const classification = classifyEnemyAi({
        parsedAi,
        skillSequence,
        skills,
        summonIds,
      });

      const attackBase = template.AttackBase?.Value ?? null;
      const attackModifyRatio = monster.AttackModifyRatio?.Value ?? 1;
      const attackEliteRatio = elite.AttackRatio?.Value ?? 1;
      const hpBase = template.HPBase?.Value ?? null;
      const hpModifyRatio = monster.HPModifyRatio?.Value ?? 1;
      const hpEliteRatio = elite.HPRatio?.Value ?? 1;
      const defenseBase = template.DefenceBase?.Value ?? null;
      const defenseModifyRatio = monster.DefenceModifyRatio?.Value ?? 1;
      const defenseEliteRatio = elite.DefenceRatio?.Value ?? 1;
      const speedBase = template.SpeedBase?.Value ?? null;
      const speedModifyRatio = monster.SpeedModifyRatio?.Value ?? 1;
      const speedEliteRatio = elite.SpeedRatio?.Value ?? 1;
      const speedModifyValue = speedOffset(template, monster);
      const passiveSkillIds = skills
        .filter((skill) => skill.skillTag === '天赋')
        .map((skill) => skill.id);

      return {
        id,
        templateId,
        name,
        planet,
        rank: lookup(RANKS, template.Rank, 'rank'),
        variant,
        sourceIds,
        weaknesses: monster.StanceWeakList.map((type) => type.toLowerCase()),
        combatStats: {
          hardLevelGroup: monster.HardLevelGroup,
          eliteGroup: monster.EliteGroup,
          hpBase,
          hpModifyRatio,
          hpEliteRatio,
          attackBase,
          attackModifyRatio,
          attackEliteRatio,
          defenseBase,
          defenseModifyRatio,
          defenseEliteRatio,
          speedBase,
          speedModifyRatio,
          speedEliteRatio,
          speedModifyValue,
          stanceBase: template.StanceBase?.Value ?? 0,
          stanceModifyRatio: monster.StanceModifyRatio?.Value ?? 1,
          stanceCount: template.StanceCount ?? 1,
          initialDelayRatio: template.InitialDelayRatio?.Value ?? 1,
          statusResistanceBase: template.StatusResistanceBase?.Value ?? 0,
          minimumFatigueRatio: template.MinimumFatigueRatio?.Value ?? 0,
          damageTypeResistance: buildResistances(monster),
          debuffResist: buildDebuffResist(monster),
        },
        summonIds,
        abilityNames: monster.AbilityNameList ?? [],
        customValueTags: monster.CustomValueTags ?? [],
        aiPath,
        jsonConfig: charPath,
        skillSequence,
        hasPassiveTalent: passiveSkillIds.length > 0,
        passiveSkillIds,
        tier: classification.tier,
        classificationReasons: classification.reasons,
        ai: parsedAi,
        skills,
        unresolved: [
          'ability_damage_multipliers_and_hit_splits_from_config_ability',
          'status_base_chance_and_duration_from_config_ability',
        ],
      };
    },
  );

  const referencedLevelGroups = new Set(
    enemies.map((enemy) => enemy.combatStats.hardLevelGroup),
  );
  const levelCurves = {};
  for (const groupId of [...referencedLevelGroups].sort((a, b) => a - b)) {
    const rows = tables.HardLevelGroup.filter(
      (row) =>
        row.HardLevelGroup === groupId && row.Level >= 1 && row.Level <= 100,
    ).sort((a, b) => a.Level - b.Level);
    check(
      rows.length === 100,
      `hardLevelGroup ${groupId}: expected 100 levels`,
    );
    levelCurves[String(groupId)] = rows.map((row) => ({
      level: row.Level,
      hpRatio: row.HPRatio?.Value ?? 1,
      attackRatio: row.AttackRatio?.Value ?? 1,
      defenseRatio: row.DefenceRatio?.Value ?? 1,
      speedRatio: row.SpeedRatio?.Value ?? 1,
      stanceRatio: row.StanceRatio?.Value ?? 1,
      statusResistance: row.StatusResistance?.Value ?? 0,
      statusProbability: row.StatusProbability?.Value ?? 0,
    }));
  }

  const summary = summarizeCatalog(enemies, monsterStatuses);
  return {
    schemaVersion: 1,
    gameVersion: '4.7.0',
    revision: REVISION,
    planets: PLANETS,
    levelCurves,
    summary,
    enemies,
  };
}

async function verifyAndLoadTables(turnbasedDir) {
  const sourceLock = await readLock();
  const source = sourceLock.sources.find(
    ({ directory }) => directory === 'turnbased',
  );
  check(
    source?.revision === REVISION,
    'enemy combat and character source revisions differ',
  );
  const textMapBytes = await readFile(join(turnbasedDir, 'TextMapCHS.json'));
  check(
    sha256(textMapBytes) === source.files['TextMap/TextMapCHS.json'],
    'invalid TextMapCHS.json',
  );
  const tables = Object.fromEntries(
    await Promise.all(
      Object.entries(BLOBS).map(async ([name, expectedSha1]) => {
        const bytes = await readFile(join(turnbasedDir, `${name}.json`));
        const gitBlobHash = createHash('sha1')
          .update(`blob ${bytes.length}\0`)
          .update(bytes)
          .digest('hex');
        check(gitBlobHash === expectedSha1, `wrong revision for ${name}.json`);
        return [name, parseJsonPreservingHashes(bytes.toString('utf8'))];
      }),
    ),
  );

  const aiLock = await readEnemyAiLock();
  check(aiLock.revision === REVISION, `wrong enemy-ai-lock revision`);
  let monsterSkills = null;
  let monsterStatuses = null;
  const aiConfigs = new Map();
  const charConfigs = new Map();

  for (const [repoPath, expectedSha256] of Object.entries(aiLock.files)) {
    const bytes = await readFile(localFilePath(turnbasedDir, repoPath));
    check(sha256(bytes) === expectedSha256, `SHA-256 mismatch for ${repoPath}`);
    const parsed = parseJsonPreservingHashes(bytes.toString('utf8'));
    if (repoPath === 'ExcelOutput/MonsterSkillConfig.json') {
      monsterSkills = parsed;
    } else if (repoPath === 'ExcelOutput/MonsterStatusConfig.json') {
      monsterStatuses = parsed;
    } else if (repoPath.startsWith('Config/ConfigAI/')) {
      aiConfigs.set(repoPath, parsed);
    } else if (repoPath.startsWith('Config/ConfigCharacter/')) {
      charConfigs.set(repoPath, parsed);
    }
  }
  check(monsterSkills && monsterStatuses, 'missing skill or status tables');

  return {
    tables,
    textMap: JSON.parse(textMapBytes.toString('utf8')),
    monsterSkills,
    monsterStatuses,
    aiConfigs,
    charConfigs,
  };
}

async function writeFormatted(filepath, content) {
  await mkdir(dirname(filepath), { recursive: true });
  const config = await resolveConfig(filepath);
  await writeFile(filepath, await format(content, { ...config, filepath }));
}

async function main() {
  const [turnbasedDir = '.m03-data/turnbased', ...extra] =
    process.argv.slice(2);
  check(
    extra.length === 0,
    'Usage: node scripts/m03/import-enemy-combat.mjs [turnbased-dir]',
  );
  const loaded = await verifyAndLoadTables(turnbasedDir);
  const fullCatalog = buildEnemyCombatCatalog(loaded);
  const compactCatalog = stripDescriptionsForCompactCatalog(fullCatalog);

  const fullPath = fileURLToPath(
    new URL('../../.m03-data/4.7.0/enemy-combat-full.json', import.meta.url),
  );
  const compactPath = fileURLToPath(
    new URL(
      '../../crates/battle-core/data/enemy-combat-4.7.0.json',
      import.meta.url,
    ),
  );
  const auditDocPath = fileURLToPath(
    new URL('../../docs/enemy-ai-audit.md', import.meta.url),
  );

  await mkdir(dirname(fullPath), { recursive: true });
  await writeFile(fullPath, `${JSON.stringify(fullCatalog, null, 2)}\n`);
  await writeFormatted(compactPath, JSON.stringify(compactCatalog, null, 2));
  await writeFormatted(auditDocPath, formatAuditMarkdown(fullCatalog));

  console.log(
    JSON.stringify(
      {
        enemyCount: fullCatalog.summary.enemyCount,
        byTier: fullCatalog.summary.byTier,
        byTierAndRank: fullCatalog.summary.byTierAndRank,
        totalSkills: fullCatalog.summary.totalSkills,
      },
      null,
      2,
    ),
  );
}

if (
  process.argv[1] &&
  resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
  main().catch((error) => {
    console.error(error);
    process.exitCode = 1;
  });
}
