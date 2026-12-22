import { invoke } from '@tauri-apps/api/core';
import type { MatchReplay } from './types';

export async function runMatch(
  teamAId: string,
  teamBId: string,
): Promise<MatchReplay> {
  return invoke<MatchReplay>('run_match', {
    request: { team_a_id: teamAId, team_b_id: teamBId },
  });
}
