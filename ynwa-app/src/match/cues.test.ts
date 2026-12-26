import { describe, expect, it } from 'vitest';
import type {
  MatchReplay,
  ReplayEvent,
  ReplayFrame,
} from '../api/types';
import {
  activeContestRings,
  activeTargetCues,
  CONTEST_RING_DURATION_MS,
  LAUNCH_CUE_ALPHA,
  LAUNCH_CUE_DURATION_MS,
  MOVE_CUE_ALPHA,
  MOVE_CUE_DURATION_MS,
  MOVE_CUE_REPEAT_GAP_MS,
  MOVE_TARGET_CHANGE_THRESHOLD_CM,
} from './cues';
import type { SampledFrame } from './replay';

function replayWith(
  events: ReplayEvent[],
  frames: ReplayFrame[] = [],
  durationMs = 3000,
): MatchReplay {
  return {
    header: {
      width_cm: 1000,
      length_cm: 2000,
      sample_rate_hz: 20,
      duration_ms: durationMs,
      teams: [
        { team_id: 'home', display_name: 'Home' },
        { team_id: 'away', display_name: 'Away' },
      ],
      players: [
        { team_index: 0, number: 1, name: 'Home 1' },
        { team_index: 0, number: 2, name: 'Home 2' },
        { team_index: 1, number: 1, name: 'Away 1' },
      ],
      zones: [],
    },
    frames,
    events,
  };
}

function frameWith(positions: Array<[number, number]>): SampledFrame {
  return {
    players: positions.map(([x_cm, z_cm]) => ({
      x_cm,
      z_cm,
      facing: 'right',
      phase: 0,
      stride: 0,
    })),
    ball: { x_cm: 0, z_cm: 0 },
    ball_owner: null,
  };
}

function moveCue(
  timestamp_ms: number,
  player_index: number,
  target_x_cm: number,
  target_z_cm: number,
): ReplayEvent {
  return {
    kind: 'target_cue',
    timestamp_ms,
    player_index,
    cue_kind: 'move',
    target_x_cm,
    target_z_cm,
  };
}

function launchCue(
  timestamp_ms: number,
  player_index: number,
  target_x_cm: number,
  target_z_cm: number,
): ReplayEvent {
  return {
    kind: 'target_cue',
    timestamp_ms,
    player_index,
    cue_kind: 'launch',
    target_x_cm,
    target_z_cm,
  };
}

function contest(timestamp_ms: number, winner: number): ReplayEvent {
  return { kind: 'possession_contest', timestamp_ms, winner };
}

function moveFadeFactor(progress: number): number {
  return progress <= 0.5 ? 1 : Math.max(0, (1 - progress) / 0.5);
}

function launchFadeFactor(progress: number): number {
  return progress <= 0.75 ? 1 : Math.max(0, (1 - progress) / 0.25);
}

describe('activeTargetCues', () => {
  const progressCases = [0, 0.5, 0.75, 0.9, 1];

  it('exposes Move cue origin, target, progress, and fading alpha', () => {
    const origin = { x_cm: 100, z_cm: 200 };
    const target = { x_cm: 500, z_cm: 600 };
    const timestamp_ms = 100;
    const replay = replayWith([
      moveCue(timestamp_ms, 1, target.x_cm, target.z_cm),
    ]);
    const frame = frameWith([
      [0, 0],
      [origin.x_cm, origin.z_cm],
      [0, 0],
    ]);

    for (const progress of progressCases) {
      const playTimeMs = timestamp_ms + MOVE_CUE_DURATION_MS * progress;
      const cues = activeTargetCues(replay, frame, playTimeMs);

      expect(cues, `progress ${progress}`).toHaveLength(1);
      expect(cues[0]).toMatchObject({
        kind: 'move',
        player_index: 1,
        origin,
        target,
        progress,
      });
      expect(MOVE_CUE_ALPHA).toBe(0.55);
      expect(cues[0].alpha).toBeCloseTo(
        MOVE_CUE_ALPHA * moveFadeFactor(progress),
      );
    }
  });

  it('exposes Launch cue origin at the event-time player position', () => {
    const timestamp_ms = 200;
    const target = { x_cm: 600, z_cm: 800 };
    const frames: ReplayFrame[] = [
      {
        timestamp_ms: 0,
        players: [
          { x_cm: 0, z_cm: 0 },
          { x_cm: 0, z_cm: 0 },
          { x_cm: 0, z_cm: 0 },
        ],
        ball: { x_cm: 0, y_cm: 0, z_cm: 0 },
        ball_owner: null,
      },
      {
        timestamp_ms: 3000,
        players: [
          { x_cm: 3000, z_cm: 3000 },
          { x_cm: 3000, z_cm: 3000 },
          { x_cm: 3000, z_cm: 3000 },
        ],
        ball: { x_cm: 3000, y_cm: 0, z_cm: 3000 },
        ball_owner: null,
      },
    ];
    const replay = replayWith(
      [launchCue(timestamp_ms, 0, target.x_cm, target.z_cm)],
      frames,
    );
    const origin = { x_cm: 200, z_cm: 200 };
    const currentFrame = frameWith([
      [900, 900],
      [900, 900],
      [900, 900],
    ]);

    for (const progress of progressCases) {
      const playTimeMs = timestamp_ms + LAUNCH_CUE_DURATION_MS * progress;
      const cues = activeTargetCues(replay, currentFrame, playTimeMs);

      expect(cues, `progress ${progress}`).toHaveLength(1);
      expect(cues[0]).toMatchObject({
        kind: 'launch',
        player_index: 0,
        origin,
        target,
        progress,
      });
      expect(cues[0].alpha).toBeCloseTo(
        LAUNCH_CUE_ALPHA * launchFadeFactor(progress),
      );
    }
  });

  it('coalesces repeated Move cues within the target change threshold and repeat gap', () => {
    const replay = replayWith([
      moveCue(0, 1, 100, 200),
      moveCue(100, 1, 150, 250),
    ]);
    const frame = frameWith([
      [0, 0],
      [10, 20],
      [30, 40],
    ]);

    const cues = activeTargetCues(replay, frame, 150);

    expect(cues).toHaveLength(1);
    expect(cues[0].target).toEqual({ x_cm: 100, z_cm: 200 });
    expect(cues[0].progress).toBeCloseTo(150 / MOVE_CUE_DURATION_MS);
  });

  it('re-emits a Move cue when the target changes by at least the threshold', () => {
    const replay = replayWith([
      moveCue(0, 1, 100, 200),
      moveCue(100, 1, 100 + MOVE_TARGET_CHANGE_THRESHOLD_CM, 200),
    ]);
    const frame = frameWith([
      [0, 0],
      [10, 20],
      [30, 40],
    ]);

    const cues = activeTargetCues(replay, frame, 150);

    expect(cues).toHaveLength(1);
    expect(cues[0].target).toEqual({
      x_cm: 100 + MOVE_TARGET_CHANGE_THRESHOLD_CM,
      z_cm: 200,
    });
    expect(cues[0].progress).toBeCloseTo(50 / MOVE_CUE_DURATION_MS);
  });

  it('re-emits the same Move target only after more than the repeat gap', () => {
    const gapCases = [
      { gap: MOVE_CUE_REPEAT_GAP_MS, expected: 0 },
      { gap: MOVE_CUE_REPEAT_GAP_MS + 1, expected: 1 },
    ];

    for (const { gap, expected } of gapCases) {
      const replay = replayWith([
        moveCue(0, 1, 100, 200),
        moveCue(gap, 1, 100, 200),
      ]);
      const frame = frameWith([
        [0, 0],
        [10, 20],
        [30, 40],
      ]);

      const cues = activeTargetCues(replay, frame, gap + 100);

      expect(cues, `gap ${gap}`).toHaveLength(expected);
      if (expected === 1) {
        expect(cues[0].progress).toBeCloseTo(100 / MOVE_CUE_DURATION_MS);
      }
    }
  });

  it('replaces an older active Move cue with the latest per player and keeps other players', () => {
    const replay = replayWith([
      moveCue(0, 1, 100, 200),
      moveCue(100, 2, 150, 250),
      moveCue(200, 1, 300, 400),
    ]);
    const frame = frameWith([
      [0, 0],
      [10, 20],
      [30, 40],
    ]);

    const cues = activeTargetCues(replay, frame, 300);

    expect(cues.map((cue) => cue.player_index).sort()).toEqual([1, 2]);
    const playerOne = cues.find((cue) => cue.player_index === 1)!;
    expect(playerOne.target).toEqual({ x_cm: 300, z_cm: 400 });
    expect(playerOne.progress).toBeCloseTo(0.25);
    const playerTwo = cues.find((cue) => cue.player_index === 2)!;
    expect(playerTwo.target).toEqual({ x_cm: 150, z_cm: 250 });
    expect(playerTwo.progress).toBeCloseTo(0.5);
  });

  it('keeps all active Launch cues within the 650 ms window', () => {
    const replay = replayWith([
      launchCue(0, 1, 100, 200),
      launchCue(100, 1, 300, 400),
    ]);
    const frame = frameWith([
      [0, 0],
      [10, 20],
      [30, 40],
    ]);

    const atThreeHundred = activeTargetCues(replay, frame, 300);
    expect(atThreeHundred).toHaveLength(2);

    const atSevenHundred = activeTargetCues(replay, frame, 700);
    expect(atSevenHundred).toHaveLength(1);
    expect(atSevenHundred[0].target).toEqual({ x_cm: 300, z_cm: 400 });
  });

  it('uses inclusive 400 ms Move and 650 ms Launch windows', () => {
    const replay = replayWith([
      moveCue(100, 1, 300, 400),
      launchCue(100, 2, 500, 600),
    ]);
    const frame = frameWith([
      [0, 0],
      [10, 20],
      [30, 40],
    ]);

    const moveOnly = (playTimeMs: number) =>
      activeTargetCues(replay, frame, playTimeMs).filter(
        (cue) => cue.kind === 'move',
      );
    const launchOnly = (playTimeMs: number) =>
      activeTargetCues(replay, frame, playTimeMs).filter(
        (cue) => cue.kind === 'launch',
      );

    expect(moveOnly(99)).toHaveLength(0);
    expect(moveOnly(100)).toHaveLength(1);
    expect(moveOnly(100 + MOVE_CUE_DURATION_MS)).toHaveLength(1);
    expect(moveOnly(100 + MOVE_CUE_DURATION_MS + 1)).toHaveLength(0);
    expect(launchOnly(99)).toHaveLength(0);
    expect(launchOnly(100 + LAUNCH_CUE_DURATION_MS)).toHaveLength(1);
    expect(launchOnly(100 + LAUNCH_CUE_DURATION_MS + 1)).toHaveLength(0);
  });
});

describe('activeContestRings', () => {
  it('emits only a winner ring with fading progress', () => {
    const replay = replayWith([contest(100, 1)]);

    const rings = activeContestRings(replay, 300);

    expect(rings).toEqual([
      { player_index: 1, progress: 0.4, alpha: 0.6 },
    ]);
  });

  it('uses an inclusive 500 ms contest window', () => {
    const replay = replayWith([contest(100, 1)]);

    expect(activeContestRings(replay, 99)).toHaveLength(0);
    expect(activeContestRings(replay, 100)).toHaveLength(1);
    expect(
      activeContestRings(replay, 100 + CONTEST_RING_DURATION_MS),
    ).toHaveLength(1);
    expect(
      activeContestRings(replay, 100 + CONTEST_RING_DURATION_MS + 1),
    ).toHaveLength(0);
  });
});
