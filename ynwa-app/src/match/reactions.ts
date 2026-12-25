import type { MatchReplay } from '../api/types';

export const GOAL_REACTION_DURATION_MS = 1200;
export const FULLTIME_REACTION_DURATION_MS = 1000;

export type PlayerPose =
  | 'run'
  | 'stand_front'
  | 'celebrate'
  | 'disappointed';

export interface GoalMoment {
  timestamp_ms: number;
  scoringTeam: 0 | 1;
}

export type ReactionScene =
  | {
      kind: 'goal';
      scoringTeam: 0 | 1;
      elapsedMs: number;
      durationMs: number;
    }
  | {
      kind: 'fulltime';
      winnerTeam: 0 | 1 | null;
      elapsedMs: number;
      durationMs: number;
    };

export interface PlayerReaction {
  pose: PlayerPose;
  progress: number;
}

const goalEventsCache = new WeakMap<MatchReplay, GoalMoment[]>();

function scoreOfTeam(
  teamStats: Array<Record<string, number>>,
  teamIndex: number,
): number {
  return Math.floor(teamStats[teamIndex]?.['score'] ?? 0);
}

export function goalEvents(replay: MatchReplay): GoalMoment[] {
  const cached = goalEventsCache.get(replay);
  if (cached) {
    return cached;
  }

  const goals: GoalMoment[] = [];
  let previousScore: [number, number] | null = null;
  for (const event of replay.events) {
    if (event.kind !== 'stats_snapshot') {
      continue;
    }
    const home = scoreOfTeam(event.team_stats, 0);
    const away = scoreOfTeam(event.team_stats, 1);
    if (previousScore !== null) {
      if (home > previousScore[0]) {
        goals.push({ timestamp_ms: event.timestamp_ms, scoringTeam: 0 });
      }
      if (away > previousScore[1]) {
        goals.push({ timestamp_ms: event.timestamp_ms, scoringTeam: 1 });
      }
    }
    previousScore = [home, away];
  }

  goalEventsCache.set(replay, goals);
  return goals;
}

export function nextGoalBetween(
  replay: MatchReplay,
  fromMs: number,
  toMs: number,
  lastTriggeredGoalMs: number,
): GoalMoment | null {
  const durationMs = replay.header.duration_ms;
  let earliest: GoalMoment | null = null;
  for (const goal of goalEvents(replay)) {
    if (
      goal.timestamp_ms <= lastTriggeredGoalMs ||
      goal.timestamp_ms <= fromMs ||
      goal.timestamp_ms > toMs ||
      goal.timestamp_ms >= durationMs
    ) {
      continue;
    }
    if (earliest === null || goal.timestamp_ms < earliest.timestamp_ms) {
      earliest = goal;
    }
  }
  return earliest;
}

function reactionProgress(elapsedMs: number, durationMs: number): number {
  if (durationMs <= 0) {
    return 1;
  }
  return Math.max(0, Math.min(1, elapsedMs / durationMs));
}

export function resolvePlayerReaction(
  scene: ReactionScene | null,
  teamIndex: number,
): PlayerReaction | null {
  if (scene === null) {
    return null;
  }
  if (scene.kind === 'goal') {
    const progress = reactionProgress(scene.elapsedMs, scene.durationMs);
    return teamIndex === scene.scoringTeam
      ? { pose: 'celebrate', progress }
      : { pose: 'disappointed', progress };
  }
  if (scene.winnerTeam === null) {
    return { pose: 'stand_front', progress: 1 };
  }
  const progress = reactionProgress(scene.elapsedMs, scene.durationMs);
  return teamIndex === scene.winnerTeam
    ? { pose: 'celebrate', progress }
    : { pose: 'disappointed', progress };
}
