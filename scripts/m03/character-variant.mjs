/** Character variant skill, trace, and eidolon builder for the M03 catalog exporter. */

import { displaySkills } from './patches.mjs';
import {
  check,
  checkParameters,
  index,
  lookup,
  numberValue,
  textValue,
} from './sources.mjs';

export const stableIds = {
  1001: 'march_7th.preservation',
  1002: 'dan_heng.hunt',
  1105: 'natasha.abundance',
  1224: 'march_7th.hunt',
  8001: 'trailblazer.destruction',
  8003: 'trailblazer.preservation',
  8005: 'trailblazer.harmony',
  8007: 'trailblazer.remembrance',
  8009: 'trailblazer.elation',
};

export const skillId = (id) => `skill.${id}`;
const traceId = (id) => `trace.${id}`;

export function params(rows, label) {
  return rows.map((row) => {
    // The exporter emits an empty value object for explicit zeroes.
    const value =
      typeof row === 'number'
        ? row
        : Object.keys(row).length === 0
          ? 0
          : row.Value;
    return numberValue(value, label, -Infinity);
  });
}

export function skillRows(tables) {
  const result = new Map();
  for (const row of tables.flat()) {
    const levels = result.get(String(row.SkillID)) ?? new Map();
    check(
      !levels.has(row.Level),
      `skill ${row.SkillID}: duplicate level ${row.Level}`,
    );
    levels.set(row.Level, row);
    result.set(String(row.SkillID), levels);
  }
  return result;
}

function requireRanks(ids, nativeRanks, source, skills) {
  check(
    ids.length === 6,
    `rank group ${ids[0]}: expected six ordinary eidolons`,
  );
  return ids.map((id, i) => {
    const rank = lookup(source, id, 'character_ranks');
    const raw = lookup(nativeRanks, id, 'AvatarRankConfig');
    check(
      rank.rank === i + 1 && raw.Rank === rank.rank,
      `rank ${id}: invalid position`,
    );
    const bonuses = Object.fromEntries(
      Object.entries(raw.SkillAddLevelList).map(([skill, bonus]) => {
        check(
          Object.hasOwn(skills, skillId(skill)),
          `rank ${id}: unregistered bonus skill ${skill}`,
        );
        check(
          Number.isInteger(bonus) && bonus > 0,
          `rank ${id}: invalid skill bonus for ${skill}`,
        );
        return [skillId(skill), bonus];
      }),
    );
    return {
      id: `eidolon.${id}`,
      name: textValue(rank.name, `rank ${id}`),
      description: textValue(rank.desc, `rank ${id}`),
      skill_bonuses: bonuses,
      parameters: params(raw.Param, `rank ${id}`),
    };
  });
}

export function buildVariant(avatar, refs, tables, propertyBonuses, label) {
  const { compact, skillLevels, rankRows, innate, rawTrees } = tables;
  const knownSkills = new Set(refs.skills);
  const upgrades = new Map();
  const traces = {};
  const tracePoints = refs.traces.map((id) =>
    lookup(compact.character_skill_trees, id, 'character_skill_trees'),
  );
  const pointsById = index(tracePoints, 'id', label);
  const progressPoints = new Set();

  for (const point of tracePoints) {
    check(
      point.levels.length === point.max_level,
      `trace ${point.id}: level count mismatch`,
    );
    for (const link of point.level_up_skills) {
      knownSkills.add(link.id);
    }
    if (point.max_level > 1) {
      check(
        point.level_up_skills.length > 0,
        `trace ${point.id}: missing skill progression links`,
      );
      const [primary, ...linked] = point.level_up_skills;
      const requirements = point.levels.map((row) => ({
        level: row.level,
        ascension: row.promotion,
      }));
      for (const target of [primary, ...linked]) {
        check(
          target.num === 1 && !upgrades.has(target.id),
          `trace ${point.id}: invalid progression for ${target.id}`,
        );
        upgrades.set(
          target.id,
          target === primary
            ? { requirements }
            : { source: skillId(primary.id) },
        );
      }
      progressPoints.add(point.id);
    }
  }

  for (const point of tracePoints) {
    if (progressPoints.has(point.id)) continue;
    const row = point.levels[0];
    const grant = point.level_up_skills[0]?.id;
    const raw = lookup(rawTrees, point.id, 'AvatarSkillTreeConfig');
    if (!point.name && raw.DefaultUnlock && grant) continue;
    const automatic = innate.has(grant) || Boolean(raw.DefaultUnlock);
    const prerequisites = point.pre_points.filter((parent) => {
      const previous = lookup(
        pointsById,
        parent,
        `trace ${point.id} prerequisite`,
      );
      return (
        !progressPoints.has(parent) &&
        !(
          !previous.name &&
          lookup(rawTrees, parent, 'AvatarSkillTreeConfig').DefaultUnlock
        )
      );
    });
    const parameters = point.params.map((rank) =>
      params(rank, `trace ${point.id}`),
    );
    checkParameters(point.desc, parameters, `trace ${point.id}`);
    traces[traceId(point.id)] = {
      name: textValue(point.name, `trace ${point.id}`),
      description: point.desc,
      requirement: { level: row.level, ascension: row.promotion },
      prerequisites: prerequisites.map(traceId),
      properties: propertyBonuses(row.properties, `trace ${point.id}`),
      parameters,
      automatic,
    };
  }

  const skills = {};
  for (const id of [...knownSkills].sort()) {
    const skill = lookup(compact.character_skills, id, 'character_skills');
    const raw = lookup(skillLevels, id, 'AvatarSkillConfig');
    check(
      Number.isInteger(skill.max_level) && skill.max_level > 0,
      `skill ${id}: invalid maximum level`,
    );
    const levels = Array.from({ length: skill.max_level }, (_, i) =>
      lookup(raw, i + 1, `skill ${id} level`),
    );
    const paired = displaySkills[id];
    const pairProgression = paired ? upgrades.get(paired) : undefined;
    const progression =
      upgrades.get(id) ??
      (pairProgression?.requirements
        ? { source: skillId(paired) }
        : pairProgression);
    const rawTalent = levels[0];
    const effects = innate.get(id) ?? [];
    const parameters = levels.map((level) =>
      params(level.ParamList, `skill ${id} level ${level.Level}`),
    );
    const description = paired ? '' : skill.desc;
    checkParameters(description, parameters, `skill ${id}`);
    skills[skillId(id)] = {
      name: skill.name,
      kind: textValue(skill.type, `skill ${id} kind`),
      description,
      parameters,
      upgrade_requirements: progression?.requirements ?? [],
      level_source: progression?.source ?? null,
      conditional_levels: effects.map((effect) => {
        const [source, minimum] = String(effect.UnlockCondition.Param).split(
          '.',
        );
        return {
          level: effect.Level,
          kind: effect.UnlockCondition.Type,
          character_id: stableIds[source] ?? `character.${source}`,
          minimum: Number(minimum),
        };
      }),
      hidden:
        Boolean(paired) ||
        !skill.name ||
        (!description && rawTalent.SkillTriggerKey === ''),
      display_skill_id: paired ? skillId(paired) : null,
    };
  }
  return {
    skills,
    traces,
    eidolons: requireRanks(
      avatar.RankIDList,
      rankRows,
      compact.character_ranks,
      skills,
    ),
    servant: null,
  };
}
