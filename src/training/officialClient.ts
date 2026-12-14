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

export const officialBattle = {
  check: (teamId: string, enemyFormationId: number) =>
    invokeForAccount<EncounterReadiness>('official_battle_check', {
      teamId,
      enemyFormationId,
    }),
  plan: (teamId: string, enemyFormationId: number, seed: number) =>
    invokeForAccount<OfficialPlanResult>('official_battle_plan', {
      teamId,
      enemyFormationId,
      seed,
    }),
  start: (teamId: string, enemyFormationId: number, seed: number) =>
    invokeForAccount<OfficialBattleView>('official_battle_start', {
      teamId,
      enemyFormationId,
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
