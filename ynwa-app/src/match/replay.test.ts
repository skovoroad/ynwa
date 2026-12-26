import { describe, expect, it } from 'vitest';
import {
  advancePlayTime,
  formatClock,
  sampleReplayAt,
  scoreAt,
  stageAt,
} from './replay';
import type {
  MatchReplay,
  ReplayEvent,
  ReplayFrame,
  ReplayStage,
} from '../api/types';

function frame(
  timestamp_ms: number,
  players: Array<[number, number]>,
  ball: [number, number, number],
  ball_owner: number | null,
): ReplayFrame {
  return {
    timestamp_ms,
    players: players.map(([x_cm, z_cm]) => ({ x_cm, z_cm })),
    ball: { x_cm: ball[0], y_cm: ball[1], z_cm: ball[2] },
    ball_owner,
  };
}

function replayWith(
  frames: ReplayFrame[],
  events: ReplayEvent[] = [],
  durationMs = 1000,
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
      players: [
        { team_index: 0, number: 1, name: 'Home 1' },
        { team_index: 0, number: 2, name: 'Home 2' },
        { team_index: 1, number: 1, name: 'Away 1' },
        { team_index: 1, number: 2, name: 'Away 2' },
      ],
      zones: [],
    },
    frames,
    events,
  };
}

function sampleReplay(): MatchReplay {
  return replayWith([
    frame(0, [[100, 100], [100, 100], [100, 500], [100, 500]], [100, 0, 100], 1),
    frame(1000, [[200, 200], [100, 100], [200, 400], [100, 500]], [200, 0, 200], null),
  ]);
}

describe('sampleReplayAt', () => {
  it('clamps times below zero and at or beyond duration', () => {
    const replay = sampleReplay();

    expect(sampleReplayAt(replay, -500)).toEqual(sampleReplayAt(replay, 0));
    expect(sampleReplayAt(replay, 1000)).toEqual(sampleReplayAt(replay, 5000));
  });

  it('returns exact frame positions on exact timestamp hits', () => {
    const replay = replayWith(
      [
        frame(0, [[0, 0]], [0, 0, 0], null),
        frame(500, [[500, 500]], [500, 0, 500], 0),
        frame(1000, [[1000, 1000]], [1000, 0, 1000], null),
      ],
      [],
      1000,
    );
    const singlePlayerReplay: MatchReplay = {
      ...replay,
      header: {
        ...replay.header,
        players: [{ team_index: 0, number: 1, name: 'Home 1' }],
      },
    };

    const sampled = sampleReplayAt(singlePlayerReplay, 500);

    expect(sampled.players[0].x_cm).toBe(500);
    expect(sampled.players[0].z_cm).toBe(500);
    expect(sampled.ball).toEqual({ x_cm: 500, z_cm: 500 });
    expect(sampled.ball_owner).toBe(0);
  });

  it('linearly interpolates player and ball coordinates mid-interval', () => {
    const sampled = sampleReplayAt(sampleReplay(), 250);

    expect(sampled.players[0]).toMatchObject({ x_cm: 125, z_cm: 125 });
    expect(sampled.players[2]).toMatchObject({ x_cm: 125, z_cm: 475 });
    expect(sampled.ball).toEqual({ x_cm: 125, z_cm: 125 });
  });

  it('handles a single-frame replay at any time', () => {
    const replay = replayWith(
      [frame(0, [[10, 20], [30, 40], [50, 60], [70, 80]], [10, 5, 20], 2)],
      [],
      0,
    );

    for (const time of [-100, 0, 500]) {
      const sampled = sampleReplayAt(replay, time);
      expect(sampled.players[0]).toMatchObject({ x_cm: 10, z_cm: 20 });
      expect(sampled.ball).toEqual({ x_cm: 10, z_cm: 20 });
      expect(sampled.ball_owner).toBe(2);
    }
  });

  it('propagates ball_owner from the leading bracketing frame', () => {
    const replay = replayWith(
      [
        frame(0, [[0, 0]], [0, 0, 0], 0),
        frame(500, [[100, 100]], [100, 0, 100], null),
        frame(1000, [[200, 200]], [200, 0, 200], 1),
      ],
      [],
      1000,
    );
    const singlePlayerReplay: MatchReplay = {
      ...replay,
      header: {
        ...replay.header,
        players: [{ team_index: 0, number: 1, name: 'Home 1' }],
      },
    };

    expect(sampleReplayAt(singlePlayerReplay, 250).ball_owner).toBe(0);
    expect(sampleReplayAt(singlePlayerReplay, 500).ball_owner).toBeNull();
    expect(sampleReplayAt(singlePlayerReplay, 750).ball_owner).toBeNull();
    expect(sampleReplayAt(singlePlayerReplay, 1000).ball_owner).toBe(1);
  });

  it('derives facing direction from horizontal movement with team defaults', () => {
    const replay = replayWith(
      [
        frame(
          0,
          [[0, 100], [0, 100], [0, 100], [0, 100]],
          [0, 0, 100],
          null,
        ),
        frame(
          1000,
          [[0, 200], [0, 100], [0, 50], [0, 100]],
          [0, 0, 100],
          null,
        ),
      ],
      [],
      1000,
    );

    const sampled = sampleReplayAt(replay, 500);
    expect(sampled.players[0].facing).toBe('right');
    expect(sampled.players[0].phase).toBe(1);
    expect(sampled.players[1].facing).toBe('right');
    expect(sampled.players[1].phase).toBe(0);
    expect(sampled.players[2].facing).toBe('left');
    expect(sampled.players[2].phase).toBe(1);
    expect(sampled.players[3].facing).toBe('left');
    expect(sampled.players[3].phase).toBe(0);
  });

  it('treats movement on either axis as running while keeping facing defaults', () => {
    const replay = replayWith(
      [
        frame(0, [[100, 100], [100, 100]], [0, 0, 100], null),
        frame(1000, [[300, 100], [100, 100]], [0, 0, 100], null),
      ],
      [],
      1000,
    );
    const twoPlayerReplay: MatchReplay = {
      ...replay,
      header: {
        ...replay.header,
        players: [
          { team_index: 0, number: 1, name: 'Home 1' },
          { team_index: 1, number: 2, name: 'Away 2' },
        ],
      },
    };

    const sampled = sampleReplayAt(twoPlayerReplay, 500);
    expect(sampled.players[0].phase).toBe(1);
    expect(sampled.players[0].facing).toBe('front');
    expect(sampled.players[1].phase).toBe(0);
    expect(sampled.players[1].facing).toBe('left');
  });

  it('uses front/back views within 10 degrees of vertical movement', () => {
    const cases: Array<{
      dx: number;
      dz: number;
      expected: 'left' | 'right' | 'front' | 'back';
    }> = [
      { dx: 1000, dz: 0, expected: 'front' },
      { dx: -1000, dz: 0, expected: 'back' },
      { dx: 1000, dz: 100, expected: 'front' },
      { dx: -1000, dz: -100, expected: 'back' },
      { dx: 1000, dz: 200, expected: 'right' },
      { dx: -1000, dz: -200, expected: 'left' },
      { dx: 0, dz: 1000, expected: 'right' },
      { dx: 0, dz: -1000, expected: 'left' },
    ];

    for (const { dx, dz, expected } of cases) {
      const replay = replayWith(
        [
          frame(0, [[1000, 1000]], [0, 0, 100], null),
          frame(1000, [[1000 + dx, 1000 + dz]], [0, 0, 100], null),
        ],
        [],
        1000,
      );
      const single: MatchReplay = {
        ...replay,
        header: {
          ...replay.header,
          players: [{ team_index: 0, number: 1, name: 'Home 1' }],
        },
      };
      expect(
        sampleReplayAt(single, 500).players[0].facing,
        `movement (${dx}, ${dz})`,
      ).toBe(expected);
    }
  });

  it('syncs the running stride with distance traveled instead of elapsed time', () => {
    const replay = replayWith(
      [
        frame(0, [[100, 100], [100, 100]], [0, 0, 0], null),
        frame(1000, [[100, 300], [100, 100]], [0, 0, 0], null),
      ],
      [],
      1000,
    );
    const twoPlayerReplay: MatchReplay = {
      ...replay,
      header: {
        ...replay.header,
        players: [
          { team_index: 0, number: 2, name: 'Home 2' },
          { team_index: 0, number: 4, name: 'Home 4' },
        ],
      },
    };

    expect(sampleReplayAt(twoPlayerReplay, 250).players[0].stride).toBe(0);
    expect(sampleReplayAt(twoPlayerReplay, 500).players[0].stride).toBe(0);
    expect(sampleReplayAt(twoPlayerReplay, 1000).players[0].stride).toBe(1);

    for (const time of [0, 250, 500, 1000]) {
      expect(sampleReplayAt(twoPlayerReplay, time).players[1].stride).toBe(0);
    }
  });

  it('does not flicker between front and left/right on lateral jitter near the threshold', () => {
    const frames = Array.from({ length: 15 }, (_, index) =>
      frame(
        index * 50,
        [[1000 + index * 20, 1000 + (index % 2) * 4]],
        [0, 0, 0],
        null,
      ),
    );
    const replay = replayWith(frames, [], 700);
    const single: MatchReplay = {
      ...replay,
      header: {
        ...replay.header,
        players: [{ team_index: 0, number: 2, name: 'Home 2' }],
      },
    };

    for (let time = 0; time <= 700; time += 50) {
      expect(
        sampleReplayAt(single, time).players[0].facing,
        `facing at ${time}ms`,
      ).toBe('front');
    }
  });

  it('uses hysteresis between the vertical and horizontal view cones', () => {
    const directions: Array<[number, number]> = [
      ...Array.from({ length: 8 }, (): [number, number] => [20, 5]),
      ...Array.from({ length: 8 }, (): [number, number] => [20, 2]),
      ...Array.from({ length: 8 }, (): [number, number] => [20, 5]),
      ...Array.from({ length: 8 }, (): [number, number] => [20, 9]),
    ];
    let x = 1000;
    let z = 1000;
    const frames = [frame(0, [[x, z]], [0, 0, 0], null)];
    directions.forEach(([dx, dz], index) => {
      x += dx;
      z += dz;
      frames.push(frame((index + 1) * 50, [[x, z]], [0, 0, 0], null));
    });
    const replay = replayWith(frames, [], directions.length * 50);
    const single: MatchReplay = {
      ...replay,
      header: {
        ...replay.header,
        players: [{ team_index: 0, number: 2, name: 'Home 2' }],
      },
    };

    expect(sampleReplayAt(single, 4 * 50).players[0].facing).toBe('right');
    expect(sampleReplayAt(single, 12 * 50).players[0].facing).toBe('front');
    expect(sampleReplayAt(single, 20 * 50).players[0].facing).toBe('front');
    expect(sampleReplayAt(single, 28 * 50).players[0].facing).toBe('right');
  });

  it('keeps the last vertical view when the player briefly stops', () => {
    const frames: ReplayFrame[] = [];
    for (let index = 0; index <= 4; index += 1) {
      frames.push(
        frame(index * 50, [[1000 + index * 20, 1000]], [0, 0, 0], null),
      );
    }
    for (let index = 5; index <= 10; index += 1) {
      frames.push(frame(index * 50, [[1080, 1000]], [0, 0, 0], null));
    }
    const replay = replayWith(frames, [], 500);
    const single: MatchReplay = {
      ...replay,
      header: {
        ...replay.header,
        players: [{ team_index: 0, number: 2, name: 'Home 2' }],
      },
    };

    for (const time of [250, 300, 400, 500]) {
      expect(
        sampleReplayAt(single, time).players[0].facing,
        `facing after stop at ${time}ms`,
      ).toBe('front');
    }
  });

  it('ignores ball.y_cm', () => {
    const low = replayWith([frame(0, [[0, 0]], [10, 0, 20], null)], [], 0);
    const high = replayWith([frame(0, [[0, 0]], [10, 999, 20], null)], [], 0);

    expect(sampleReplayAt(low, 0)).toEqual(sampleReplayAt(high, 0));
  });
});

describe('scoreAt', () => {
  it('returns 0:0 before any snapshot and for empty events', () => {
    expect(scoreAt(replayWith([], []), 0)).toEqual([0, 0]);
    expect(
      scoreAt(
        replayWith([], [
          {
            kind: 'stats_snapshot',
            timestamp_ms: 500,
            team_stats: [{ score: 1 }, { score: 0 }],
          },
        ]),
        499,
      ),
    ).toEqual([0, 0]);
  });

  it('applies step-function StatsSnapshot updates across timestamps', () => {
    const replay = replayWith(
      [],
      [
        {
          kind: 'stats_snapshot',
          timestamp_ms: 0,
          team_stats: [{}, {}],
        },
        {
          kind: 'stats_snapshot',
          timestamp_ms: 500,
          team_stats: [{ score: 1 }, { score: 0 }],
        },
        {
          kind: 'stats_snapshot',
          timestamp_ms: 1000,
          team_stats: [{ score: 1 }, { score: 2.9 }],
        },
      ],
      1000,
    );

    const cases: Array<[number, [number, number]]> = [
      [0, [0, 0]],
      [499, [0, 0]],
      [500, [1, 0]],
      [999, [1, 0]],
      [1000, [1, 2]],
      [5000, [1, 2]],
    ];

    for (const [time, expected] of cases) {
      expect(scoreAt(replay, time), `score at ${time}ms`).toEqual(expected);
    }
  });

  it('ignores stage_change events while resolving the latest StatsSnapshot', () => {
    const replay = replayWith(
      [],
      [
        {
          kind: 'stats_snapshot',
          timestamp_ms: 0,
          team_stats: [{ score: 0 }, { score: 0 }],
        },
        { kind: 'stage_change', timestamp_ms: 0, stage: 'setup' },
        {
          kind: 'stats_snapshot',
          timestamp_ms: 500,
          team_stats: [{ score: 1 }, { score: 0 }],
        },
        { kind: 'stage_change', timestamp_ms: 600, stage: 'play' },
        { kind: 'stage_change', timestamp_ms: 700, stage: 'setup' },
        {
          kind: 'stats_snapshot',
          timestamp_ms: 1000,
          team_stats: [{ score: 1 }, { score: 2 }],
        },
      ],
      1000,
    );

    const cases: Array<[number, [number, number]]> = [
      [0, [0, 0]],
      [499, [0, 0]],
      [500, [1, 0]],
      [650, [1, 0]],
      [750, [1, 0]],
      [999, [1, 0]],
      [1000, [1, 2]],
    ];

    for (const [time, expected] of cases) {
      expect(scoreAt(replay, time), `score at ${time}ms`).toEqual(expected);
    }
  });
});

describe('stageAt', () => {
  it('resolves the active stage before, at, and after transitions', () => {
    const replay = replayWith(
      [],
      [
        { kind: 'stage_change', timestamp_ms: 100, stage: 'setup' },
        { kind: 'stage_change', timestamp_ms: 400, stage: 'play' },
        { kind: 'stage_change', timestamp_ms: 900, stage: 'setup' },
      ],
      1000,
    );

    const cases: Array<[number, ReplayStage | null]> = [
      [0, null],
      [99, null],
      [100, 'setup'],
      [399, 'setup'],
      [400, 'play'],
      [899, 'play'],
      [900, 'setup'],
      [5000, 'setup'],
    ];

    for (const [time, expected] of cases) {
      expect(stageAt(replay, time), `stage at ${time}ms`).toBe(expected);
    }
  });

  it('returns null when no stage_change events are present', () => {
    const replay = replayWith(
      [],
      [
        {
          kind: 'stats_snapshot',
          timestamp_ms: 0,
          team_stats: [{}, {}],
        },
      ],
      1000,
    );

    expect(stageAt(replay, 0)).toBeNull();
    expect(stageAt(replay, 500)).toBeNull();
  });
});

describe('advancePlayTime', () => {
  const stageReplay = (
    events: ReplayEvent[],
    durationMs = 2000,
  ): MatchReplay => replayWith([], events, durationMs);

  it('advances setup at 2x and play or missing stages at 1x', () => {
    const setup = stageReplay([
      { kind: 'stage_change', timestamp_ms: 0, stage: 'setup' },
    ]);
    const play = stageReplay([
      { kind: 'stage_change', timestamp_ms: 0, stage: 'play' },
    ]);
    const noStages = stageReplay([]);

    expect(advancePlayTime(setup, 0, 100)).toBe(200);
    expect(advancePlayTime(setup, 100, 100)).toBe(300);
    expect(advancePlayTime(play, 100, 100)).toBe(200);
    expect(advancePlayTime(noStages, 100, 100)).toBe(200);
  });

  it('clamps exact boundaries while crossing setup to play', () => {
    const replay = stageReplay([
      { kind: 'stage_change', timestamp_ms: 0, stage: 'setup' },
      { kind: 'stage_change', timestamp_ms: 500, stage: 'play' },
    ]);

    const cases: Array<[number, number, number]> = [
      [0, 250, 500],
      [0, 300, 550],
      [400, 50, 500],
      [400, 100, 550],
      [500, 100, 600],
    ];

    for (const [current, delta, expected] of cases) {
      expect(
        advancePlayTime(replay, current, delta),
        `advance from ${current}ms by ${delta}ms`,
      ).toBe(expected);
    }
  });

  it('clamps exact boundaries while crossing play to setup', () => {
    const replay = stageReplay([
      { kind: 'stage_change', timestamp_ms: 0, stage: 'play' },
      { kind: 'stage_change', timestamp_ms: 500, stage: 'setup' },
    ]);

    const cases: Array<[number, number, number]> = [
      [0, 500, 500],
      [0, 600, 700],
      [400, 100, 500],
      [400, 150, 600],
    ];

    for (const [current, delta, expected] of cases) {
      expect(
        advancePlayTime(replay, current, delta),
        `advance from ${current}ms by ${delta}ms`,
      ).toBe(expected);
    }
  });

  it('consumes multiple transitions within one delta and clamps to duration', () => {
    const replay = stageReplay([
      { kind: 'stage_change', timestamp_ms: 0, stage: 'setup' },
      { kind: 'stage_change', timestamp_ms: 400, stage: 'play' },
      { kind: 'stage_change', timestamp_ms: 600, stage: 'setup' },
      { kind: 'stage_change', timestamp_ms: 900, stage: 'play' },
    ]);

    expect(advancePlayTime(replay, 0, 500)).toBe(800);
    expect(advancePlayTime(replay, 0, 2000)).toBe(2000);
    expect(advancePlayTime(replay, 950, 500)).toBe(1450);
    expect(advancePlayTime(replay, 2000, 100)).toBe(2000);
  });

  it('clamps setup advances at duration', () => {
    const replay = stageReplay(
      [{ kind: 'stage_change', timestamp_ms: 0, stage: 'setup' }],
      1000,
    );

    expect(advancePlayTime(replay, 0, 750)).toBe(1000);
    expect(advancePlayTime(replay, 900, 100)).toBe(1000);
  });
});

describe('formatClock', () => {
  it('formats 00:00, sub-minute, and multi-minute values', () => {
    const cases: Array<[number, string]> = [
      [-1000, '00:00'],
      [0, '00:00'],
      [999, '00:00'],
      [1000, '00:01'],
      [59999, '00:59'],
      [60000, '01:00'],
      [65000, '01:05'],
      [125000, '02:05'],
      [600000, '10:00'],
    ];

    for (const [ms, expected] of cases) {
      expect(formatClock(ms), `formatClock(${ms})`).toBe(expected);
    }
  });
});


describe('cue event filtering', () => {
  it('ignores target_cue and possession_contest events in stageAt, scoreAt, and advancePlayTime', () => {
    const replay = replayWith(
      [],
      [
        {
          kind: 'stats_snapshot',
          timestamp_ms: 0,
          team_stats: [{ score: 0 }, { score: 0 }],
        },
        { kind: 'stage_change', timestamp_ms: 0, stage: 'setup' },
        {
          kind: 'target_cue',
          timestamp_ms: 100,
          player_index: 0,
          cue_kind: 'move',
          target_x_cm: 100,
          target_z_cm: 200,
        },
        {
          kind: 'possession_contest',
          timestamp_ms: 150,
          winner: 0,
        },
        {
          kind: 'stats_snapshot',
          timestamp_ms: 500,
          team_stats: [{ score: 1 }, { score: 0 }],
        },
        { kind: 'stage_change', timestamp_ms: 500, stage: 'play' },
        {
          kind: 'target_cue',
          timestamp_ms: 600,
          player_index: 1,
          cue_kind: 'launch',
          target_x_cm: 300,
          target_z_cm: 400,
        },
        {
          kind: 'possession_contest',
          timestamp_ms: 700,
          winner: 1,
        },
      ],
      2000,
    );

    expect(stageAt(replay, -1)).toBeNull();
    expect(stageAt(replay, 250)).toBe('setup');
    expect(stageAt(replay, 550)).toBe('play');
    expect(stageAt(replay, 650)).toBe('play');
    expect(scoreAt(replay, 250)).toEqual([0, 0]);
    expect(scoreAt(replay, 550)).toEqual([1, 0]);
    expect(advancePlayTime(replay, 0, 1000)).toBe(1250);
    expect(advancePlayTime(replay, 450, 100)).toBe(575);
  });
});
