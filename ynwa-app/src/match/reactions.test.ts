import { describe, expect, it } from 'vitest';
import type { MatchReplay, ReplayEvent } from '../api/types';
import {
  FULLTIME_REACTION_DURATION_MS,
  GOAL_REACTION_DURATION_MS,
  goalEvents,
  nextGoalBetween,
  resolvePlayerReaction,
  type ReactionScene,
} from './reactions';

function replayWithEvents(
  events: ReplayEvent[],
  durationMs = 4000,
): MatchReplay {
  return {
    header: {
      width_cm: 6800,
      length_cm: 10500,
      sample_rate_hz: 20,
      duration_ms: durationMs,
      teams: [
        { team_id: 'home', display_name: 'Home' },
        { team_id: 'away', display_name: 'Away' },
      ],
      players: [],
      zones: [],
    },
    frames: [],
    events,
  };
}

function stats(
  timestamp_ms: number,
  homeScore: number,
  awayScore: number,
  extra: Record<string, number> = {},
): ReplayEvent {
  return {
    kind: 'stats_snapshot',
    timestamp_ms,
    team_stats: [
      { score: homeScore, ...extra },
      { score: awayScore, ...extra },
    ],
  };
}

describe('reaction durations', () => {
  it('exposes the configured goal and full-time reaction durations', () => {
    expect(GOAL_REACTION_DURATION_MS).toBe(1200);
    expect(FULLTIME_REACTION_DURATION_MS).toBe(1000);
  });
});

describe('goalEvents', () => {
  it.each([
    {
      name: 'no events',
      events: [] as ReplayEvent[],
      expected: [],
    },
    {
      name: 'only tied zero snapshots',
      events: [stats(0, 0, 0), stats(1000, 0, 0)],
      expected: [],
    },
    {
      name: 'home goal',
      events: [stats(0, 0, 0), stats(1000, 1, 0)],
      expected: [{ timestamp_ms: 1000, scoringTeam: 0 }],
    },
    {
      name: 'away goal',
      events: [stats(0, 0, 0), stats(1500, 0, 1)],
      expected: [{ timestamp_ms: 1500, scoringTeam: 1 }],
    },
    {
      name: 'multiple alternating goals',
      events: [
        stats(0, 0, 0),
        stats(1000, 1, 0),
        stats(2000, 1, 1),
        stats(3000, 2, 1),
      ],
      expected: [
        { timestamp_ms: 1000, scoringTeam: 0 },
        { timestamp_ms: 2000, scoringTeam: 1 },
        { timestamp_ms: 3000, scoringTeam: 0 },
      ],
    },
    {
      name: 'non-score stat updates',
      events: [
        stats(0, 0, 0),
        stats(1000, 0, 0, { fouls: 1, shots: 2 }),
        stats(2000, 0, 0, { fouls: 2 }),
      ],
      expected: [],
    },
    {
      name: 'decreasing or repeated scores',
      events: [stats(0, 1, 1), stats(1000, 1, 1), stats(2000, 0, 0)],
      expected: [],
    },
    {
      name: 'non-stats_snapshot events',
      events: [
        stats(0, 0, 0),
        {
          kind: 'stage_change',
          timestamp_ms: 500,
          stage: 'play',
        } as ReplayEvent,
        {
          kind: 'future_event',
          timestamp_ms: 750,
        } as unknown as ReplayEvent,
        stats(1000, 1, 0),
      ],
      expected: [{ timestamp_ms: 1000, scoringTeam: 0 }],
    },
  ])('extracts $name', ({ events, expected }) => {
    expect(goalEvents(replayWithEvents(events))).toEqual(expected);
  });
});

describe('nextGoalBetween', () => {
  const goals = [
    stats(0, 0, 0),
    stats(1000, 1, 0),
    stats(2500, 1, 1),
  ];

  it.each([
    {
      name: 'before goal',
      fromMs: 0,
      toMs: 500,
      lastTriggeredGoalMs: -1,
      expected: null,
    },
    {
      name: 'crossing goal',
      fromMs: 500,
      toMs: 1200,
      lastTriggeredGoalMs: -1,
      expected: { timestamp_ms: 1000, scoringTeam: 0 },
    },
    {
      name: 'exact boundary',
      fromMs: 0,
      toMs: 1000,
      lastTriggeredGoalMs: -1,
      expected: { timestamp_ms: 1000, scoringTeam: 0 },
    },
    {
      name: 'starting exactly at goal timestamp',
      fromMs: 1000,
      toMs: 2000,
      lastTriggeredGoalMs: -1,
      expected: null,
    },
    {
      name: 'already triggered goal skipped',
      fromMs: 500,
      toMs: 1500,
      lastTriggeredGoalMs: 1000,
      expected: null,
    },
    {
      name: 'next goal after triggered one',
      fromMs: 500,
      toMs: 2600,
      lastTriggeredGoalMs: 1000,
      expected: { timestamp_ms: 2500, scoringTeam: 1 },
    },
    {
      name: 'multiple goals in one delta returns earliest',
      fromMs: 500,
      toMs: 3000,
      lastTriggeredGoalMs: -1,
      expected: { timestamp_ms: 1000, scoringTeam: 0 },
    },
  ])('handles $name', ({ fromMs, toMs, lastTriggeredGoalMs, expected }) => {
    expect(
      nextGoalBetween(
        replayWithEvents(goals, 4000),
        fromMs,
        toMs,
        lastTriggeredGoalMs,
      ),
    ).toEqual(expected);
  });

  it('ignores a goal exactly at duration_ms in favor of full-time', () => {
    const replay = replayWithEvents(
      [stats(0, 0, 0), stats(2000, 1, 0)],
      2000,
    );
    expect(nextGoalBetween(replay, 0, 2000, -1)).toBeNull();
  });
});

describe('resolvePlayerReaction', () => {
  it('returns null when no reaction scene is active', () => {
    expect(resolvePlayerReaction(null, 0)).toBeNull();
    expect(resolvePlayerReaction(null, 1)).toBeNull();
  });

  it.each([
    {
      name: 'goal scoring vs conceding teams',
      scene: {
        kind: 'goal',
        scoringTeam: 0,
        elapsedMs: 600,
        durationMs: GOAL_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 0,
      expected: { pose: 'celebrate', progress: 0.5 },
    },
    {
      name: 'goal conceding team',
      scene: {
        kind: 'goal',
        scoringTeam: 0,
        elapsedMs: 600,
        durationMs: GOAL_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 1,
      expected: { pose: 'disappointed', progress: 0.5 },
    },
    {
      name: 'goal progress clamped below zero',
      scene: {
        kind: 'goal',
        scoringTeam: 1,
        elapsedMs: -100,
        durationMs: GOAL_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 1,
      expected: { pose: 'celebrate', progress: 0 },
    },
    {
      name: 'goal progress clamped above one',
      scene: {
        kind: 'goal',
        scoringTeam: 1,
        elapsedMs: 5000,
        durationMs: GOAL_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 0,
      expected: { pose: 'disappointed', progress: 1 },
    },
    {
      name: 'full-time draw home team',
      scene: {
        kind: 'fulltime',
        winnerTeam: null,
        elapsedMs: 0,
        durationMs: 0,
      } satisfies ReactionScene,
      teamIndex: 0,
      expected: { pose: 'stand_front', progress: 1 },
    },
    {
      name: 'full-time draw away team',
      scene: {
        kind: 'fulltime',
        winnerTeam: null,
        elapsedMs: 0,
        durationMs: 0,
      } satisfies ReactionScene,
      teamIndex: 1,
      expected: { pose: 'stand_front', progress: 1 },
    },
    {
      name: 'full-time home winner',
      scene: {
        kind: 'fulltime',
        winnerTeam: 0,
        elapsedMs: 500,
        durationMs: FULLTIME_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 0,
      expected: { pose: 'celebrate', progress: 0.5 },
    },
    {
      name: 'full-time home loser',
      scene: {
        kind: 'fulltime',
        winnerTeam: 0,
        elapsedMs: 500,
        durationMs: FULLTIME_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 1,
      expected: { pose: 'disappointed', progress: 0.5 },
    },
    {
      name: 'full-time away winner',
      scene: {
        kind: 'fulltime',
        winnerTeam: 1,
        elapsedMs: 250,
        durationMs: FULLTIME_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 1,
      expected: { pose: 'celebrate', progress: 0.25 },
    },
    {
      name: 'full-time away loser',
      scene: {
        kind: 'fulltime',
        winnerTeam: 1,
        elapsedMs: 250,
        durationMs: FULLTIME_REACTION_DURATION_MS,
      } satisfies ReactionScene,
      teamIndex: 0,
      expected: { pose: 'disappointed', progress: 0.25 },
    },
  ])('resolves $name', ({ scene, teamIndex, expected }) => {
    expect(resolvePlayerReaction(scene, teamIndex)).toEqual(expected);
  });
});
