import apocalypticShadowData from '../../data/endgame/apocalyptic-shadow.json';
import mocFloor12Data from '../../data/endgame/memory-of-chaos-floor12.json';
import preview from '../team/enemy-preview.json';
import { enemies } from '../team/enemyCatalog';
import type { EnemyFormation } from '../team/enemyFormationClient';
import type { EnemySource } from './officialClient';

export type EnemyPickerTab = 'moc' | 'as' | 'custom';

export type EndgameEnemyEntry = {
  slot: string;
  monsterId: number;
  templateId: number;
  name: string;
  rank: string;
  phaseCount: number;
  weaknesses: string[];
  stats: {
    singleBarHp: number;
    estimatedTotalHp: number;
    attack: number;
    defense: number;
    speed: number;
  };
};

export type EndgameWave = {
  wave: number;
  enemies: EndgameEnemyEntry[];
};

export type EndgameNode = {
  node: number;
  label: string;
  stageId: number;
  level: number;
  recommendedElements: string[];
  waves: EndgameWave[];
};

export type EndgameBuff = { id: number; name: string; desc: string };

export type MocPeriod = {
  groupId: number;
  mazeId: number;
  name: string;
  floor: number;
  beginTime: string | null;
  endTime: string | null;
  turbulenceBuff: EndgameBuff | null;
  nodes: EndgameNode[];
};

export type AsDifficulty = {
  mazeId: number;
  difficulty: number;
  mazeBuff: EndgameBuff | null;
  nodes: EndgameNode[];
};

export type AsPeriod = {
  groupId: number;
  name: string;
  beginTime: string | null;
  endTime: string | null;
  buffChoices: { node1: EndgameBuff[]; node2: EndgameBuff[] } | null;
  difficulties: AsDifficulty[];
};

export type SelectedEnemyMember = {
  key: string;
  wave: number;
  name: string;
  level: number;
  avatar: string | null;
  singleBarHp?: number;
  phaseCount?: number;
};

export type SelectedEnemyEncounter = {
  key: string;
  mode: EnemyPickerTab;
  modeLabel: string;
  title: string;
  subtitle: string;
  stageBuff?: EndgameBuff | null;
  source: EnemySource;
  members: SelectedEnemyMember[];
  avatars: Record<string, string | null>;
};

// Asia server patch launch dates, newest first (mirrors src/characters/releaseOrder.ts).
const VERSION_BOUNDARIES: [string, string][] = [
  ['2026-11-11', '4.7'],
  ['2026-09-28', '4.6'],
  ['2026-08-26', '4.5'],
  ['2026-07-15', '4.4'],
  ['2026-06-01', '4.3'],
  ['2026-04-22', '4.2'],
  ['2026-03-25', '4.1'],
  ['2026-02-13', '4.0'],
  ['2025-12-17', '3.8'],
  ['2025-11-05', '3.7'],
  ['2025-09-24', '3.6'],
  ['2025-08-13', '3.5'],
  ['2025-07-02', '3.4'],
  ['2025-05-21', '3.3'],
  ['2025-04-09', '3.2'],
  ['2025-02-26', '3.1'],
  ['2025-01-15', '3.0'],
  ['2024-12-04', '2.7'],
  ['2024-10-23', '2.6'],
  ['2024-09-10', '2.5'],
  ['2024-07-31', '2.4'],
  ['2024-06-19', '2.3'],
  ['2024-05-08', '2.2'],
  ['2024-03-27', '2.1'],
  ['2024-02-06', '2.0'],
  ['2023-12-27', '1.6'],
  ['2023-11-15', '1.5'],
];

const FALLBACK_VERSIONS: Record<number, string> = {
  1014: '2.2',
  1034: '4.5',
  1035: '4.6',
};

const sourceIdToCatalog = new Map<
  string,
  { id: string; avatar: string | null }
>();
for (const entry of preview.enemies) {
  const item = { id: entry.id, avatar: entry.avatar ?? null };
  sourceIdToCatalog.set(entry.id, item);
  for (const sid of entry.sourceIds ?? []) {
    sourceIdToCatalog.set(String(sid), item);
  }
}

export const mocPeriods: MocPeriod[] = [
  ...(mocFloor12Data.periods as MocPeriod[]),
].reverse();

export const asPeriods: AsPeriod[] = [
  ...(apocalypticShadowData.periods as AsPeriod[]),
].reverse();

const elementNames: Record<string, string> = {
  physical: '物理',
  fire: '火',
  ice: '冰',
  thunder: '雷',
  wind: '风',
  quantum: '量子',
  imaginary: '虚数',
};

export function formatElementList(elements: string[]): string {
  return elements.map((el) => elementNames[el] ?? el).join(' / ');
}

export function formatDateRange(
  beginTime: string | null,
  endTime: string | null,
): string {
  const start = beginTime ? beginTime.slice(0, 10) : '';
  const end = endTime ? endTime.slice(0, 10) : '';
  if (start && end) return `${start} ~ ${end}`;
  return start || end || '日期未收录';
}

export function resolvePeriodVersion(
  groupId: number,
  beginTime: string | null,
): string {
  if (beginTime) {
    // Endgame cycles launch on Mondays, up to 2 days before a Wednesday patch day.
    const date = new Date(`${beginTime.slice(0, 10)}T00:00:00Z`);
    date.setUTCDate(date.getUTCDate() + 2);
    const shifted = date.toISOString().slice(0, 10);
    for (const [start, version] of VERSION_BOUNDARIES) {
      if (shifted >= start) return version;
    }
  }
  return FALLBACK_VERSIONS[groupId] ?? '未知版本';
}

export function formatPeriodOptionLabel(
  groupId: number,
  name: string,
  beginTime: string | null,
  endTime: string | null,
): string {
  const version = resolvePeriodVersion(groupId, beginTime);
  const range = formatDateRange(beginTime, endTime);
  return `${version} 版本 · ${name}（${range}）`;
}

export function formatCompactHp(hp: number): string {
  if (hp >= 100_000_000) return `${(hp / 100_000_000).toFixed(2)}亿`;
  if (hp >= 10_000) return `${(hp / 10_000).toFixed(1)}万`;
  return hp.toLocaleString('zh-CN');
}

export function resolveEnemyAvatar(monsterId: number): string | null {
  return sourceIdToCatalog.get(String(monsterId))?.avatar ?? null;
}

function resolveCatalogEntry(monsterId: number) {
  const raw = String(monsterId);
  return sourceIdToCatalog.get(raw) ?? { id: raw, avatar: null };
}

function buildPresetEncounter({
  key,
  mode,
  modeLabel,
  title,
  subtitle,
  node,
  buffIds,
}: {
  key: string;
  mode: 'moc' | 'as';
  modeLabel: string;
  title: string;
  subtitle: string;
  node: EndgameNode;
  buffIds?: number[];
}): SelectedEnemyEncounter {
  const singleWave = node.waves.length <= 1;
  const avatars: Record<string, string | null> = {};
  const members: SelectedEnemyMember[] = [];
  const waves = node.waves.map((wave, waveIndex) =>
    wave.enemies.map((enemy, slotIndex) => {
      const resolved = resolveCatalogEntry(enemy.monsterId);
      const unitId = singleWave
        ? `enemy.slot${slotIndex + 1}`
        : `enemy.w${waveIndex + 1}.slot${slotIndex + 1}`;
      avatars[unitId] = resolved.avatar;
      members.push({
        key: unitId,
        wave: wave.wave,
        name: enemy.name,
        level: node.level,
        avatar: resolved.avatar,
        singleBarHp: enemy.stats.singleBarHp,
        phaseCount: enemy.phaseCount,
      });
      return {
        enemy_id: resolved.id,
        name: enemy.name,
        level: node.level,
        hp: enemy.stats.singleBarHp,
        attack: enemy.stats.attack,
        defense: enemy.stats.defense,
      };
    }),
  );

  return {
    key,
    mode,
    modeLabel,
    title,
    subtitle,
    source:
      buffIds && buffIds.length > 0
        ? { kind: 'preset', waves, buff_ids: buffIds }
        : { kind: 'preset', waves },
    members,
    avatars,
  };
}

export function buildMocEncounter(
  period: MocPeriod,
  node: EndgameNode,
): SelectedEnemyEncounter {
  const version = resolvePeriodVersion(period.groupId, period.beginTime);
  return buildPresetEncounter({
    key: `moc:${period.groupId}:${node.node}`,
    mode: 'moc',
    modeLabel: `混沌回忆 ${version}`,
    title: `${period.name} · ${node.label}`,
    subtitle: `${version} 版本 · ${formatDateRange(period.beginTime, period.endTime)} · Lv.${node.level}`,
    node,
  });
}

export function buildAsEncounter(
  period: AsPeriod,
  difficulty: AsDifficulty,
  node: EndgameNode,
  stageBuff?: EndgameBuff | null,
): SelectedEnemyEncounter {
  const version = resolvePeriodVersion(period.groupId, period.beginTime);
  const buffSuffix = stageBuff ? ` · ${stageBuff.name}` : '';
  const buffIds: number[] = [];
  if (difficulty.mazeBuff?.id) buffIds.push(difficulty.mazeBuff.id);
  if (stageBuff?.id) buffIds.push(stageBuff.id);
  return {
    ...buildPresetEncounter({
      key: `as:${period.groupId}:${difficulty.difficulty}:${node.node}`,
      mode: 'as',
      modeLabel: `末日幻影 ${version} · 难度 ${difficulty.difficulty}`,
      title: `${period.name} · ${node.label}`,
      subtitle: `${version} 版本 · ${formatDateRange(period.beginTime, period.endTime)} · Lv.${node.level}${buffSuffix}`,
      node,
      buffIds,
    }),
    stageBuff: stageBuff ?? null,
  };
}

export function buildCustomEncounter(
  formation: EnemyFormation,
): SelectedEnemyEncounter {
  const members: SelectedEnemyMember[] = [];
  const avatars: Record<string, string | null> = {};
  formation.slots.forEach((slot, position) => {
    if (!slot) return;
    const unitId = `enemy.slot${position + 1}`;
    const info = enemies.get(slot.enemy_id);
    const avatar = info?.avatar ?? null;
    avatars[unitId] = avatar;
    members.push({
      key: unitId,
      wave: 1,
      name: info?.name ?? `敌人 ${slot.enemy_id}`,
      level: slot.level,
      avatar,
    });
  });

  return {
    key: `custom:${formation.id}`,
    mode: 'custom',
    modeLabel: '自定义编队',
    title: formation.name,
    subtitle: `${members.length} 个敌方单位`,
    source: { kind: 'custom', formation_id: formation.id },
    members,
    avatars,
  };
}
