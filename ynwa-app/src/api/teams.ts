import { invoke } from '@tauri-apps/api/core';
import type { TeamSummary } from './types';

export async function listTeams(): Promise<TeamSummary[]> {
  return invoke<TeamSummary[]>('list_teams');
}
