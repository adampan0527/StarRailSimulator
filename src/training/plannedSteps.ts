import type { Command, Name, PlannedReplay } from './client';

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
