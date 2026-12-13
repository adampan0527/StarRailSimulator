import xxhash from 'xxhash-wasm';
import {
  buildVariant,
  params,
  skillId,
  skillRows,
  stableIds,
} from './character-variant.mjs';
export { params };
import {
  check,
  checkParameters,
  checkedPromotions,
  index,
  lookup,
  numberValue,
  promotionIndex,
  sameIds,
  textValue,
} from './sources.mjs';

const specialResources = {
  1220: 'flying_aureus',
  1308: 'slashed_dream',
  1407: 'newbud',
  1408: 'coreflame',
  1415: 'recollection',
  1511: 'wish_power',
};

const jsonEqual = (left, right) =>
  JSON.stringify(left) === JSON.stringify(right);
const characterStats = {
  hp: ['HPBase', 'HPAdd'],
  atk: ['AttackBase', 'AttackAdd'],
  def: ['DefenceBase', 'DefenceAdd'],
  spd: ['SpeedBase'],
  taunt: ['BaseAggro'],
  crit_rate: ['CriticalChance'],
  crit_dmg: ['CriticalDamage'],
};

function compareGender(male, female, compact, skills, config) {
  const prefix = (id) => (ref) =>
    ref.replace(new RegExp(`^(1?)${id}`), '$1avatar');
  const normalMale = prefix(male.id);
  const normalFemale = prefix(female.id);
  const skillSignature = (id) => {
    const levels = lookup(skills, id, 'Trailblazer skill levels');
    const first = levels.get(1);
    return [
      first.AttackType,
      [...levels.values()].map((level) => level.ParamList),
    ];
  };
  const bases = (avatar) => avatar.SkillList.map(String);
  const aliases =
    config.get(male.id).BaseAvatarID === config.get(female.id).BaseAvatarID;
  check(
    aliases &&
      male.element === female.element &&
      male.path === female.path &&
      male.max_sp === female.max_sp &&
      jsonEqual(
        compact.character_promotions[male.id].values,
        compact.character_promotions[female.id].values,
      ) &&
      jsonEqual(
        bases(male.raw).map(skillSignature),
        bases(female.raw).map(skillSignature),
      ) &&
      jsonEqual(
        male.skill_trees.map(normalMale),
        female.skill_trees.map(normalFemale),
      ),
    `Trailblazer aliases ${male.id} / ${female.id} differ`,
  );
}

export async function buildCharacters(
  compact,
  native,
  toPath,
  toElement,
  propertyBonuses,
) {
  const released = index(
    [...native.AvatarConfig, ...native.AvatarConfigLD].filter(
      (row) => row.Release,
    ),
    'AvatarID',
    'released characters',
  );
  sameIds(
    new Set(Object.keys(compact.characters)),
    new Set(released.keys()),
    'character release roster',
  );
  const enhanced = index(
    native.AvatarConfigEnhanced,
    'AvatarID',
    'AvatarConfigEnhanced',
  );
  const shapes = index(
    native.MultiplePathAvatarConfig,
    'AvatarID',
    'MultiplePathAvatarConfig',
  );
  const servants = index(
    native.AvatarServantConfig,
    'ServantID',
    'AvatarServantConfig',
  );
  const promotions = promotionIndex(
    [...native.AvatarPromotionConfig, ...native.AvatarPromotionConfigLD],
    'AvatarID',
    'AvatarPromotionConfig',
  );
  const skillLevels = skillRows([
    native.AvatarSkillConfig,
    native.AvatarSkillConfigLD,
    native.AvatarServantSkillConfig,
  ]);
  const rankRows = index(
    [...native.AvatarRankConfig, ...native.AvatarRankConfigLD],
    'RankID',
    'character rank rows',
  );
  const rawTrees = index(
    [...native.AvatarSkillTreeConfig, ...native.AvatarSkillTreeConfigLD].filter(
      (row) => row.Level === 1,
    ),
    'PointID',
    'character trace rows',
  );
  const innate = new Map();
  for (const row of native.AvatarSeriesSkill) {
    const key = String(row.SkillID);
    const alternatives = innate.get(key) ?? [];
    check(
      !alternatives.some((item) => item.Level === row.Level),
      `innate skill ${key}: duplicate level`,
    );
    alternatives.push(row);
    innate.set(key, alternatives);
  }
  // The 4.7.0 source uses obfuscated column names for these three entries.
  const special = index(
    native.AvatarExRankConfig,
    'ACCJKGEKHKP',
    'AvatarExRankConfig',
  );
  const { h64 } = await xxhash();
  const text = (key) => textValue(native.TextMapCHS[h64(key).toString()], key);
  const textHash = (key) =>
    textValue(native.TextMapCHS[key.Hash], String(key.Hash));
  const data = {};
  const roster = [];
  for (const [id, raw] of released) {
    const avatar = lookup(compact.characters, id, 'characters');
    const capacity = raw.SPNeed?.Value ?? null;
    check(
      avatar.id === id &&
        avatar.path === raw.AvatarBaseType &&
        avatar.element === raw.DamageType &&
        avatar.max_sp === capacity,
      `character ${id}: source identity, path, element or resource mismatch`,
    );
    if (id.startsWith('8') && Number(id) % 2 === 0) continue;
    const sourceIds = [id];
    if (id.startsWith('8')) {
      const alias = String(Number(id) + 1);
      compareGender(
        { ...avatar, raw },
        {
          ...lookup(compact.characters, alias, 'Trailblazer alias'),
          raw: released.get(alias),
        },
        compact,
        skillLevels,
        shapes,
      );
      sourceIds.push(alias);
    }
    const upgrade = enhanced.get(id);
    const upgradeSkills = new Set(upgrade?.SkillList.map(String));
    const servant = servants.get(`1${id}`);
    const initialSkills = [
      ...new Set([
        ...raw.SkillList.map(String),
        ...avatar.skills.filter((skill) => !upgradeSkills.has(skill)),
        ...(servant?.SkillIDList ?? []).map(String),
      ]),
    ];
    const initialTraces = [];
    const enhancedTraces = [];
    for (const point of avatar.skill_trees) {
      const nativePoint = lookup(rawTrees, point, 'AvatarSkillTreeConfig');
      check(nativePoint.AvatarID === Number(id), `trace ${point}: wrong owner`);
      (nativePoint.EnhancedID ? enhancedTraces : initialTraces).push(point);
    }
    const tables = { compact, skillLevels, rankRows, innate, rawTrees };
    const variants = {
      base: buildVariant(
        raw,
        { skills: initialSkills, traces: initialTraces },
        tables,
        propertyBonuses,
        id,
      ),
    };
    const servantStat = (base, inheritance, skill) => ({
      base,
      inheritance,
      skill_id: skill ? skillId(skill) : null,
    });
    if (servant) {
      variants.base.servant = {
        name: textHash(servant.ServantName),
        skill_ids: servant.SkillIDList.map(skillId),
        hp: servantStat(servant.HPBase, servant.HPInherit, servant.HPSkill),
        speed: servantStat(
          servant.SpeedBase,
          servant.SpeedInherit,
          servant.SpeedSkill,
        ),
        aggro: numberValue(
          servant.Aggro.Value,
          `servant ${servant.ServantID} aggro`,
        ),
      };
    }
    if (upgrade) {
      check(
        enhancedTraces.length > 0,
        `character ${id}: missing enhanced traces`,
      );
      variants.novaflare = buildVariant(
        upgrade,
        { skills: [...upgradeSkills], traces: enhancedTraces },
        tables,
        propertyBonuses,
        id,
      );
    }
    const extra = special.get(id);
    const specialRank = extra
      ? {
          id: `affinitive.${extra.PHFMCACHFIJ}`,
          name: text(extra.OENAMINOLLF),
          description: text(extra.NMAHGFAPENI),
          skill_bonuses: {},
          parameters: params(extra.NNACKOBKFGE, `affinitive eidolon ${id}`),
        }
      : null;
    if (specialRank)
      checkParameters(
        specialRank.description,
        [specialRank.parameters],
        `affinitive eidolon ${id}`,
      );
    const formId = stableIds[id] ?? `character.${id}`;
    check(!Object.hasOwn(data, formId), `duplicate form ID ${formId}`);
    data[formId] = {
      name: id.startsWith('8')
        ? '开拓者'
        : textValue(avatar.name, `character ${id}`),
      source_ids: sourceIds,
      rarity: avatar.rarity,
      path: toPath(avatar.path),
      element: toElement(avatar.element),
      resource: {
        kind: specialResources[id] ?? 'energy',
        capacity,
      },
      promotions: checkedPromotions(
        lookup(compact.character_promotions, id, 'character_promotions').values,
        promotions,
        id,
        characterStats,
      ),
      default_variant: upgrade ? 'novaflare' : 'base',
      variants,
      affinitive_eidolon: specialRank,
    };
    roster.push({
      id: formId,
      source_ids: sourceIds,
      variants: Object.fromEntries(
        Object.entries(variants).map(([variant, value]) => [
          variant,
          {
            skills: Object.keys(value.skills),
            traces: Object.keys(value.traces),
            eidolons: value.eidolons.map((rank) => rank.id),
          },
        ]),
      ),
      affinitive_eidolon: specialRank?.id ?? null,
    });
  }
  sameIds(
    new Set(roster.flatMap((row) => row.source_ids)),
    new Set(released.keys()),
    'character form mapping',
  );
  return { characters: data, roster };
}
