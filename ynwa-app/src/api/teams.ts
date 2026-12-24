import { invoke } from '@tauri-apps/api/core';
import type {
  PlayerSkillsUpdate,
  SkillBudgetRules,
  TeamDetails,
  TeamSummary,
} from './types';

export async function listTeams(): Promise<TeamSummary[]> {
  return invoke<TeamSummary[]>('list_teams');
}

export async function getTeam(teamId: string): Promise<TeamDetails> {
  return invoke<TeamDetails>('get_team', { teamId });
}

export async function saveTeam(
  teamId: string,
  team: TeamDetails,
): Promise<void> {
  return invoke<void>('save_team', {
    request: { team_id: teamId, team },
  });
}

export async function getSkillBudgetRules(): Promise<SkillBudgetRules> {
  return invoke<SkillBudgetRules>('get_skill_budget_rules');
}

export async function saveTeamSkills(
  teamId: string,
  players: PlayerSkillsUpdate[],
): Promise<void> {
  return invoke<void>('save_team_skills', {
    request: { team_id: teamId, players },
  });
}
