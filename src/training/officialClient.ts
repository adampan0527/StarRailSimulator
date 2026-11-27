import { invoke } from '@tauri-apps/api/core';
import { invokeForAccount } from '../relic-export/accounts';
import type { BattleView, Command } from './client';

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

export const officialBattle = {
  check: (teamId: string, enemyFormationId: number) =>
    invokeForAccount<EncounterReadiness>('official_battle_check', {
      teamId,
      enemyFormationId,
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
