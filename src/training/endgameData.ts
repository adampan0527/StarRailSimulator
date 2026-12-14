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

export type MocPeriod = {
  groupId: number;
  mazeId: number;
  name: string;
  floor: number;
  beginTime: string | null;
  endTime: string | null;
  turbulenceBuff: { id: number; name: string; desc: string } | null;
  nodes: EndgameNode[];
};

export type AsDifficulty = {
  mazeId: number;
  difficulty: number;
  mazeBuff: { id: number; name: string; desc: string } | null;
  nodes: EndgameNode[];
};

export type AsPeriod = {
  groupId: number;
  name: string;
  beginTime: string | null;
  endTime: string | null;
  difficulties: AsDifficulty[];
};

export type SelectedEnemyMember = {
  key: string;
  wave: number;
  name: string;
  level: number;
  singleBarHp?: number;
  phaseCount?: number;
};

export type SelectedEnemyEncounter = {
  key: string;
  mode: EnemyPickerTab;
  modeLabel: string;
  title: string;
  subtitle: string;
  source: EnemySource;
  members: SelectedEnemyMember[];
  avatars: Record<string, string | null>;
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

export function formatCompactHp(hp: number): string {
  if (hp >= 100_000_000) return `${(hp / 100_000_000).toFixed(2)}亿`;
  if (hp >= 10_000) return `${(hp / 10_000).toFixed(1)}万`;
  return hp.toLocaleString('zh-CN');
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
}: {
  key: string;
  mode: 'moc' | 'as';
  modeLabel: string;
  title: string;
  subtitle: string;
  node: EndgameNode;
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
    source: { kind: 'preset', waves },
    members,
    avatars,
  };
}

export function buildMocEncounter(
  period: MocPeriod,
  node: EndgameNode,
): SelectedEnemyEncounter {
  return buildPresetEncounter({
    key: `moc:${period.groupId}:${node.node}`,
    mode: 'moc',
    modeLabel: '混沌回忆 12 层',
    title: `${period.name} · ${node.label}`,
    subtitle: `${formatDateRange(period.beginTime, period.endTime)} · Lv.${node.level}`,
    node,
  });
}

export function buildAsEncounter(
  period: AsPeriod,
  difficulty: AsDifficulty,
  node: EndgameNode,
): SelectedEnemyEncounter {
  return buildPresetEncounter({
    key: `as:${period.groupId}:${difficulty.difficulty}:${node.node}`,
    mode: 'as',
    modeLabel: `末日幻影 难度 ${difficulty.difficulty}`,
    title: `${period.name} · ${node.label}`,
    subtitle: `${formatDateRange(period.beginTime, period.endTime)} · Lv.${node.level}`,
    node,
  });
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
    avatars[unitId] = info?.avatar ?? null;
    members.push({
      key: unitId,
      wave: 1,
      name: info?.name ?? `敌人 ${slot.enemy_id}`,
      level: slot.level,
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
