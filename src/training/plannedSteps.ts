import type { BattleEvent, Command, Name, PlannedReplay } from './client';

const SPARXIE_CHARACTER_ID = 'character.1501';

export type PlannedStepGroup = {
  key: string;
  actor_id: string;
  action: Command['action'];
  target_id: string | null;
  av_micros: number;
  startIndex: number;
  endIndex: number;
  count: number;
};

export type PlannedOrderItem =
  | {
      kind: 'command';
      key: string;
      stepIndex: number;
      group: PlannedStepGroup;
    }
  | {
      kind: 'aha';
      key: string;
      targetStep: number;
      av_micros: number;
      title: string;
      detail: string;
    }
  | {
      kind: 'enemy';
      key: string;
      targetStep: number;
      av_micros: number;
      actor_id: string;
    };

/**
 * Collapses consecutive Sparxie skill presses within the same turn (same AV)
 * into a single visual action-order entry while preserving exact replay frame indices.
 */
export function groupPlannedCommands(
  commands: Command[],
  frames: PlannedReplay['frames'],
  byId: Map<string, Name>,
): PlannedStepGroup[] {
  const groups: PlannedStepGroup[] = [];
  for (let index = 0; index < commands.length; index++) {
    const command = commands[index];
    const avMicros = frames[index]?.snapshot.av_micros ?? 0;
    const isSparxieSkill =
      command.action === 'skill' &&
      byId.get(command.actor_id)?.character_id === SPARXIE_CHARACTER_ID;
    const previous = groups[groups.length - 1];
    if (
      isSparxieSkill &&
      previous &&
      previous.actor_id === command.actor_id &&
      previous.action === 'skill' &&
      previous.av_micros === avMicros
    ) {
      previous.endIndex = index + 1;
      previous.count += 1;
      continue;
    }
    groups.push({
      key: `${command.decision_index}`,
      actor_id: command.actor_id,
      action: command.action,
      target_id: command.target_id,
      av_micros: avMicros,
      startIndex: index,
      endIndex: index + 1,
      count: 1,
    });
  }
  return groups;
}

function appendSystemEvents(
  items: PlannedOrderItem[],
  slice: BattleEvent[],
  targetStep: number,
  prefix: string,
  byId: Map<string, Name>,
) {
  slice.forEach((event, idx) => {
    const { kind } = event;
    if (kind.event === 'aha_instant') {
      const detail = kind.detail as { punchline?: number; extra?: boolean };
      items.push({
        kind: 'aha',
        key: `${prefix}-aha-${idx}`,
        targetStep,
        av_micros: event.av_micros,
        title: detail?.extra ? '阿哈时刻（额外回合）' : '阿哈时刻',
        detail: `计入 ${detail?.punchline ?? 0} 笑点`,
      });
    } else if (kind.event === 'ascended_aha_instant') {
      const detail = kind.detail as { bliss?: number; extra?: boolean };
      items.push({
        kind: 'aha',
        key: `${prefix}-asc-aha-${idx}`,
        targetStep,
        av_micros: event.av_micros,
        title: detail?.extra
          ? '欢愉升格·阿哈时刻（额外）'
          : '欢愉升格·阿哈时刻',
        detail: `计入 ${detail?.bliss ?? 0} 爽点`,
      });
    } else if (
      kind.event === 'turn_started' &&
      event.source_id &&
      !byId.get(event.source_id)?.character_id &&
      event.source_id.startsWith('enemy.')
    ) {
      items.push({
        kind: 'enemy',
        key: `${prefix}-enemy-${idx}`,
        targetStep,
        av_micros: event.av_micros,
        actor_id: event.source_id,
      });
    }
  });
}

export function buildPlannedOrderItems(
  groups: PlannedStepGroup[],
  frames: PlannedReplay['frames'],
  events: BattleEvent[],
  byId: Map<string, Name>,
): PlannedOrderItem[] {
  const items: PlannedOrderItem[] = [];
  if (frames.length > 0) {
    appendSystemEvents(
      items,
      events.slice(0, frames[0].event_count),
      0,
      'init',
      byId,
    );
  }
  for (let i = 0; i < groups.length; i++) {
    const group = groups[i];
    items.push({
      kind: 'command',
      key: `cmd-${group.key}`,
      stepIndex: i,
      group,
    });
    const prevCount = frames[group.startIndex]?.event_count ?? 0;
    const endCount = frames[group.endIndex]?.event_count ?? prevCount;
    appendSystemEvents(
      items,
      events.slice(prevCount, endCount),
      i + 1,
      `step-${i}`,
      byId,
    );
  }
  return items;
}
