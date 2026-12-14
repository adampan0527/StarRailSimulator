import { invoke } from '@tauri-apps/api/core';
import { invokeForAccount } from '../relic-export/accounts';
import type { BattleView, Command, Name, PlannedReplay } from './client';

export type EncounterReadiness = {
  ready: boolean;
  unsupported_allies: string[];
  unsupported_enemies: string[];
  empty_ally_team: boolean;
  empty_enemy_formation: boolean;
};

export type OfficialBattleView = BattleView & {
  seed: number;
  can_undo: boolean;
  legal_actions: Command[];
};

export type VictorySolution = {
  av_micros: number;
  commands: Command[];
};

export type VictorySearch = {
  exact: boolean;
  evaluated: number;
  budget: number;
  victory: VictorySolution | null;
};

export type OfficialPlanResult = {
  seed: number;
  result: VictorySearch;
  names: Name[];
  replay: PlannedReplay | null;
};

export type PresetEnemySlot = {
  enemy_id: string;
  name?: string;
  level: number;
  hp?: number;
  attack?: number;
  defense?: number;
};

export type EnemySource =
  | { kind: 'custom'; formation_id: number }
  | { kind: 'preset'; waves: PresetEnemySlot[][]; buff_ids?: number[] };

export const officialBattle = {
  check: (teamId: string, enemySource: EnemySource) =>
    invokeForAccount<EncounterReadiness>('official_battle_check', {
      teamId,
      enemySource,
    }),
  plan: (teamId: string, enemySource: EnemySource, seed: number) =>
    invokeForAccount<OfficialPlanResult>('official_battle_plan', {
      teamId,
      enemySource,
      seed,
    }),
  start: (teamId: string, enemySource: EnemySource, seed: number) =>
    invokeForAccount<OfficialBattleView>('official_battle_start', {
      teamId,
      enemySource,
      seed,
    }),
  command: (sessionId: number, command: Command) =>
    invoke<OfficialBattleView>('official_battle_command', {
      sessionId,
      command,
    }),
  undo: (sessionId: number) =>
    invoke<OfficialBattleView>('official_battle_undo', { sessionId }),
};
