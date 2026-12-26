import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { MatchReplay } from '../api/types';
import {
  CONTEST_RING_MAX_RADIUS_PX,
  CONTEST_RING_MIN_RADIUS_PX,
  MAX_RUN_TRAIL_LENGTH_PX,
  MIN_CUE_ARROW_LENGTH_PX,
  RUN_TRAIL_DISTANCE_FRACTION,
  RUN_TRAIL_MAX_DOT_RADIUS_PX,
  RUN_TRAIL_MAX_DOTS,
  RUN_TRAIL_MIN_DOT_RADIUS_PX,
  RUN_TRAIL_MIN_DOTS,
  RUN_TRAIL_RADIUS_SPACING_FACTOR,
  RUN_TRAIL_RADIUS_TAPER,
  RUN_TRAIL_SPACING_PX,
  renderMatch,
  resetRendererCache,
} from './renderer2d';
import { LAUNCH_CUE_ALPHA, MOVE_CUE_ALPHA } from './cues';
import { AWAY_COLOR, HOME_COLOR, playerKitColor } from './sprites';
import type { SampledFrame } from './replay';
import {
  BASE_SIZE,
  callsMatching,
  createMockContext,
  project,
  replayWith,
  type RecordedCall,
} from './renderer2dTestUtils';

describe('renderMatch pitch cues', () => {
  beforeEach(() => {
    resetRendererCache();
  });

  afterEach(() => {
    resetRendererCache();
  });

  function cueReplay(
    events: MatchReplay['events'],
    frames: MatchReplay['frames'] = [],
  ): MatchReplay {
    const replay = replayWith();
    replay.events = events;
    replay.frames = frames;
    return replay;
  }

  function cueFrame(positions: Array<[number, number]>): SampledFrame {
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

  function fillArcs(calls: RecordedCall[], color: string) {
    return callsMatching(
      calls,
      (call) => call.op === 'arc' && call.fillStyle === color,
    );
  }

  function hasPointCall(
    calls: RecordedCall[],
    op: string,
    strokeStyle: string,
    x: number,
    y: number,
    tolerance = 1e-3,
  ): boolean {
    return calls.some(
      (call) =>
        call.op === op &&
        call.strokeStyle === strokeStyle &&
        Math.abs(call.args[0] - x) <= tolerance &&
        Math.abs(call.args[1] - y) <= tolerance,
    );
  }

  function singleProjected(
    points: Array<{ x_cm: number; z_cm: number }>,
    header: MatchReplay['header'],
  ) {
    return points.map((point) => project(point.x_cm, point.z_cm, BASE_SIZE, header));
  }

  function expectedRunTrail(fullDistancePx: number, progress: number) {
    const fullLength = Math.max(
      MIN_CUE_ARROW_LENGTH_PX,
      Math.min(
        MAX_RUN_TRAIL_LENGTH_PX,
        fullDistancePx * RUN_TRAIL_DISTANCE_FRACTION,
      ),
    );
    const trailLength = Math.max(
      MIN_CUE_ARROW_LENGTH_PX,
      fullLength * (1 - progress),
    );
    const count = Math.max(
      RUN_TRAIL_MIN_DOTS,
      Math.min(
        RUN_TRAIL_MAX_DOTS,
        Math.round(trailLength / RUN_TRAIL_SPACING_PX),
      ),
    );
    const spacing = trailLength / count;
    const baseRadius = Math.max(
      RUN_TRAIL_MIN_DOT_RADIUS_PX,
      Math.min(
        RUN_TRAIL_MAX_DOT_RADIUS_PX,
        spacing * RUN_TRAIL_RADIUS_SPACING_FACTOR,
      ),
    );
    return { fullLength, trailLength, count, baseRadius };
  }

  it('draws no cues when showCues is omitted or false', () => {
    const replay = cueReplay([
      {
        kind: 'target_cue',
        timestamp_ms: 100,
        player_index: 0,
        cue_kind: 'move',
        target_x_cm: 800,
        target_z_cm: 1500,
      },
      {
        kind: 'target_cue',
        timestamp_ms: 100,
        player_index: 0,
        cue_kind: 'launch',
        target_x_cm: 900,
        target_z_cm: 1500,
      },
      {
        kind: 'possession_contest',
        timestamp_ms: 100,
        winner: 0,
      },
    ]);
    const frame = cueFrame([
      [100, 200],
      [300, 400],
    ]);

    for (const flags of [{}, { showCues: false }] as const) {
      const { ctx, calls } = createMockContext();
      renderMatch(ctx, {
        replay,
        frame,
        size: BASE_SIZE,
        playTimeMs: 300,
        ...flags,
      });

      expect(callsMatching(calls, (call) => call.op === 'arc')).toHaveLength(0);
    }
  });

  it('draws team-colored trail dots in front of the player with no target dot', () => {
    const target = { x_cm: 800, z_cm: 1500 };
    const replay = cueReplay([
      {
        kind: 'target_cue',
        timestamp_ms: 100,
        player_index: 0,
        cue_kind: 'move',
        target_x_cm: target.x_cm,
        target_z_cm: target.z_cm,
      },
      {
        kind: 'target_cue',
        timestamp_ms: 100,
        player_index: 1,
        cue_kind: 'move',
        target_x_cm: target.x_cm,
        target_z_cm: target.z_cm,
      },
    ]);
    const origins = [
      { x_cm: 100, z_cm: 200 },
      { x_cm: 300, z_cm: 400 },
    ];
    const frame = cueFrame([
      [origins[0].x_cm, origins[0].z_cm],
      [origins[1].x_cm, origins[1].z_cm],
    ]);
    const progress = 0.2;
    const playTimeMs = 100 + 400 * progress;
    const { ctx, calls } = createMockContext();

    renderMatch(ctx, {
      replay,
      frame,
      size: BASE_SIZE,
      playTimeMs,
      showCues: true,
    });

    expect(callsMatching(calls, (call) => call.op === 'setLineDash')).toHaveLength(
      0,
    );

    for (const [playerIndex, color] of [
      [0, HOME_COLOR],
      [1, AWAY_COLOR],
    ] as const) {
      const player = replay.header.players[playerIndex];
      expect(color).toBe(playerKitColor(player.team_index, player.number));
      const originPx = project(
        origins[playerIndex].x_cm,
        origins[playerIndex].z_cm,
        BASE_SIZE,
        replay.header,
      );
      const targetPx = project(
        target.x_cm,
        target.z_cm,
        BASE_SIZE,
        replay.header,
      );
      const fullDx = targetPx.x - originPx.x;
      const fullDy = targetPx.y - originPx.y;
      const fullDistance = Math.hypot(fullDx, fullDy);
      const expected = expectedRunTrail(fullDistance, progress);
      const unitX = fullDx / fullDistance;
      const unitY = fullDy / fullDistance;

      const arcs = fillArcs(calls, color);
      expect(arcs).toHaveLength(expected.count);
      expect(arcs.every((call) => call.globalAlpha === MOVE_CUE_ALPHA)).toBe(
        true,
      );
      expect(
        arcs.some(
          (call) =>
            Math.abs(call.args[0] - targetPx.x) < 1e-3 &&
            Math.abs(call.args[1] - targetPx.y) < 1e-3,
        ),
        `no target dot for player ${playerIndex}`,
      ).toBe(false);

      const sortedTrail = [...arcs].sort(
        (a, b) =>
          Math.hypot(a.args[0] - originPx.x, a.args[1] - originPx.y) -
          Math.hypot(b.args[0] - originPx.x, b.args[1] - originPx.y),
      );
      for (let index = 0; index < expected.count; index += 1) {
        const distance =
          expected.trailLength * ((index + 1) / expected.count);
        const expectedX = originPx.x + unitX * distance;
        const expectedY = originPx.y + unitY * distance;
        expect(sortedTrail[index].args[0]).toBeCloseTo(expectedX, 3);
        expect(sortedTrail[index].args[1]).toBeCloseTo(expectedY, 3);
        const taper =
          1 -
          (RUN_TRAIL_RADIUS_TAPER * index) /
            Math.max(1, expected.count - 1);
        expect(sortedTrail[index].args[2]).toBeCloseTo(
          expected.baseRadius * taper,
          3,
        );
        expect(
          Math.hypot(
            sortedTrail[index].args[0] - originPx.x,
            sortedTrail[index].args[1] - originPx.y,
          ),
        ).toBeLessThanOrEqual(MAX_RUN_TRAIL_LENGTH_PX);
      }
      expect(MAX_RUN_TRAIL_LENGTH_PX).toBe(96);
    }
  });

  it('shrinks and quickly fades run trail dots as progress advances', () => {
    const replay = cueReplay([
      {
        kind: 'target_cue',
        timestamp_ms: 100,
        player_index: 0,
        cue_kind: 'move',
        target_x_cm: 800,
        target_z_cm: 1500,
      },
    ]);
    const frame = cueFrame([
      [100, 200],
      [0, 0],
    ]);
    const renderAt = (progress: number) => {
      const { ctx, calls } = createMockContext();
      renderMatch(ctx, {
        replay,
        frame,
        size: BASE_SIZE,
        playTimeMs: 100 + 400 * progress,
        showCues: true,
      });
      return calls;
    };

    const originPx = project(100, 200, BASE_SIZE, replay.header);
    const maxTrailDistance = (calls: RecordedCall[]) => {
      const arcs = fillArcs(calls, HOME_COLOR);
      return Math.max(
        ...arcs.map((call) =>
          Math.hypot(call.args[0] - originPx.x, call.args[1] - originPx.y),
        ),
      );
    };

    const early = renderAt(0.2);
    const late = renderAt(0.9);
    expect(maxTrailDistance(late)).toBeLessThan(maxTrailDistance(early));
    expect(fillArcs(late, HOME_COLOR)[0].globalAlpha).toBeLessThan(
      fillArcs(early, HOME_COLOR)[0].globalAlpha,
    );
  });

  it('scales dot count with target distance using bounded spacing', () => {
    const cases: Array<[number, number]> = [
      [10, 2],
      [40, 2],
      [80, 3],
      [200, 8],
      [384, 12],
      [600, 12],
    ];
    const counts: number[] = [];

    for (const [distancePx, expectedCount] of cases) {
      const replayHeader = replayWith().header;
      const origin = { x_cm: 500, z_cm: 500 };
      const scaleZ = BASE_SIZE.pitchW / replayHeader.length_cm;
      const target = {
        x_cm: origin.x_cm,
        z_cm: origin.z_cm + distancePx / scaleZ,
      };
      const replay = cueReplay([
        {
          kind: 'target_cue',
          timestamp_ms: 0,
          player_index: 0,
          cue_kind: 'move',
          target_x_cm: target.x_cm,
          target_z_cm: target.z_cm,
        },
      ]);
      const frame = cueFrame([
        [origin.x_cm, origin.z_cm],
        [0, 0],
      ]);
      const { ctx, calls } = createMockContext();

      renderMatch(ctx, {
        replay,
        frame,
        size: BASE_SIZE,
        playTimeMs: 0,
        showCues: true,
      });

      const originPx = project(
        origin.x_cm,
        origin.z_cm,
        BASE_SIZE,
        replay.header,
      );
      const targetPx = project(
        target.x_cm,
        target.z_cm,
        BASE_SIZE,
        replay.header,
      );
      const fullDistance = Math.hypot(
        targetPx.x - originPx.x,
        targetPx.y - originPx.y,
      );
      const expected = expectedRunTrail(fullDistance, 0);
      const arcs = fillArcs(calls, HOME_COLOR);
      expect(arcs, `distance ${distancePx}px`).toHaveLength(expectedCount);
      expect(expected.count).toBe(expectedCount);
      expect(expected.trailLength).toBeLessThanOrEqual(
        MAX_RUN_TRAIL_LENGTH_PX,
      );
      expect(expected.trailLength).toBeLessThanOrEqual(fullDistance + 1e-6);
      expect(expected.fullLength).toBeLessThanOrEqual(
        MAX_RUN_TRAIL_LENGTH_PX,
      );
      counts.push(arcs.length);

      const distances = arcs
        .map((call) =>
          Math.hypot(call.args[0] - originPx.x, call.args[1] - originPx.y),
        )
        .sort((a, b) => a - b);
      expect(distances[distances.length - 1]).toBeCloseTo(
        expected.trailLength,
        3,
      );
      const expectedSpacing = expected.trailLength / expectedCount;
      for (let index = 0; index < expectedCount; index += 1) {
        expect(distances[index]).toBeCloseTo(
          expectedSpacing * (index + 1),
          3,
        );
        expect(arcs[index].args[2]).toBeLessThanOrEqual(
          RUN_TRAIL_MAX_DOT_RADIUS_PX,
        );
        expect(arcs[index].args[2]).toBeGreaterThanOrEqual(
          RUN_TRAIL_MIN_DOT_RADIUS_PX * 0.7,
        );
      }
    }

    for (let index = 1; index < counts.length; index += 1) {
      expect(counts[index]).toBeGreaterThanOrEqual(counts[index - 1]);
    }
    expect(counts[0]).toBe(RUN_TRAIL_MIN_DOTS);
    expect(counts[counts.length - 1]).toBe(RUN_TRAIL_MAX_DOTS);
  });

  it('skips degenerate run cues shorter than the minimum visible length', () => {
    const replay = cueReplay([
      {
        kind: 'target_cue',
        timestamp_ms: 0,
        player_index: 0,
        cue_kind: 'move',
        target_x_cm: 500,
        target_z_cm: 1001,
      },
    ]);
    const frame = cueFrame([
      [500, 1000],
      [0, 0],
    ]);
    const { ctx, calls } = createMockContext();

    renderMatch(ctx, {
      replay,
      frame,
      size: BASE_SIZE,
      playTimeMs: 0,
      showCues: true,
    });

    expect(fillArcs(calls, HOME_COLOR)).toHaveLength(0);
    expect(fillArcs(calls, AWAY_COLOR)).toHaveLength(0);
  });

  it('draws run trail, team-colored Launch arrow, and contest rings together with showCues', () => {
    const frames = [0, 1000].map((timestamp_ms) => ({
      timestamp_ms,
      players: [
        { x_cm: timestamp_ms, z_cm: timestamp_ms },
        { x_cm: timestamp_ms, z_cm: timestamp_ms },
      ],
      ball: { x_cm: timestamp_ms, y_cm: 0, z_cm: timestamp_ms },
      ball_owner: null,
    }));
    const replay = cueReplay(
      [
        {
          kind: 'target_cue',
          timestamp_ms: 100,
          player_index: 0,
          cue_kind: 'move',
          target_x_cm: 800,
          target_z_cm: 1500,
        },
        {
          kind: 'target_cue',
          timestamp_ms: 100,
          player_index: 1,
          cue_kind: 'launch',
          target_x_cm: 800,
          target_z_cm: 900,
        },
        {
          kind: 'possession_contest',
          timestamp_ms: 100,
          winner: 0,
        },
      ],
      frames,
    );
    const frame = cueFrame([
      [100, 200],
      [300, 400],
    ]);
    const { ctx, calls } = createMockContext();

    renderMatch(ctx, {
      replay,
      frame,
      size: BASE_SIZE,
      playTimeMs: 300,
      showCues: true,
    });

    const originPx = project(100, 200, BASE_SIZE, replay.header);
    const targetPx = project(800, 1500, BASE_SIZE, replay.header);
    const expected = expectedRunTrail(
      Math.hypot(targetPx.x - originPx.x, targetPx.y - originPx.y),
      0.5,
    );
    expect(fillArcs(calls, HOME_COLOR)).toHaveLength(expected.count);
    expect(
      callsMatching(
        calls,
        (call) =>
          call.op === 'stroke' &&
          call.strokeStyle === AWAY_COLOR &&
          call.lineWidth === 2,
      ).length,
    ).toBeGreaterThan(0);
    expect(
      callsMatching(
        calls,
        (call) => call.op === 'arc' && call.strokeStyle === HOME_COLOR,
      ).length,
    ).toBeGreaterThan(0);
  });

  it('draws Launch arrows in the kicker team kit color', () => {
    const frames = [0, 1000].map((timestamp_ms) => ({
      timestamp_ms,
      players: [
        { x_cm: timestamp_ms, z_cm: timestamp_ms },
        { x_cm: timestamp_ms, z_cm: timestamp_ms },
      ],
      ball: { x_cm: timestamp_ms, y_cm: 0, z_cm: timestamp_ms },
      ball_owner: null,
    }));

    for (const [playerIndex, expectedColor] of [
      [0, HOME_COLOR],
      [1, AWAY_COLOR],
    ] as const) {
      const replay = cueReplay(
        [
          {
            kind: 'target_cue',
            timestamp_ms: 100,
            player_index: playerIndex,
            cue_kind: 'launch',
            target_x_cm: 800,
            target_z_cm: 900,
          },
        ],
        frames,
      );
      const frame = cueFrame([
        [100, 200],
        [300, 400],
      ]);
      const progress = 0.5;
      const playTimeMs = 100 + 650 * progress;
      const origin = { x_cm: 100, z_cm: 100 };
      const target = { x_cm: 800, z_cm: 900 };
      const tail = {
        x_cm: origin.x_cm + (target.x_cm - origin.x_cm) * progress,
        z_cm: origin.z_cm + (target.z_cm - origin.z_cm) * progress,
      };
      const [expectedTail, expectedTarget] = singleProjected(
        [tail, target],
        replay.header,
      );
      const { ctx, calls } = createMockContext();

      renderMatch(ctx, {
        replay,
        frame,
        size: BASE_SIZE,
        playTimeMs,
        showCues: true,
      });

      expect(
        hasPointCall(
          calls,
          'moveTo',
          expectedColor,
          expectedTail.x,
          expectedTail.y,
        ),
        `launch tail for player ${playerIndex}`,
      ).toBe(true);
      expect(
        hasPointCall(
          calls,
          'lineTo',
          expectedColor,
          expectedTarget.x,
          expectedTarget.y,
        ),
        `launch tip for player ${playerIndex}`,
      ).toBe(true);
      const launchStroke = calls.find(
        (call) =>
          call.op === 'stroke' &&
          call.strokeStyle === expectedColor &&
          call.lineWidth === 2,
      );
      expect(launchStroke).toBeDefined();
      expect(launchStroke!.globalAlpha).toBeCloseTo(LAUNCH_CUE_ALPHA);
      expect(fillArcs(calls, HOME_COLOR)).toHaveLength(0);
      expect(fillArcs(calls, AWAY_COLOR)).toHaveLength(0);
    }
  });

  it('expands and fades only the winner ring in the winning team kit color', () => {
    const cases = [
      { winner: 0, color: HOME_COLOR },
      { winner: 1, color: AWAY_COLOR },
    ] as const;

    for (const { winner, color } of cases) {
      const replay = cueReplay([
        {
          kind: 'possession_contest',
          timestamp_ms: 100,
          winner,
        },
      ]);
      const frame = cueFrame([
        [100, 200],
        [300, 400],
      ]);

      const renderAt = (playTimeMs: number) => {
        const { ctx, calls } = createMockContext();
        renderMatch(ctx, {
          replay,
          frame,
          size: BASE_SIZE,
          playTimeMs,
          showCues: true,
        });
        return calls;
      };

      const start = renderAt(100).filter((call) => call.op === 'arc');
      const early = renderAt(150).filter((call) => call.op === 'arc');
      const later = renderAt(300).filter((call) => call.op === 'arc');

      expect(start, `winner ${winner}`).toHaveLength(1);
      expect(early, `winner ${winner}`).toHaveLength(1);
      expect(later, `winner ${winner}`).toHaveLength(1);
      expect(start[0].strokeStyle).toBe(color);
      expect(early[0].strokeStyle).toBe(color);
      expect(later[0].strokeStyle).toBe(color);
      expect(start[0].args[2]).toBeCloseTo(CONTEST_RING_MIN_RADIUS_PX);
      expect(early[0].args[2]).toBeCloseTo(
        CONTEST_RING_MIN_RADIUS_PX +
          (CONTEST_RING_MAX_RADIUS_PX - CONTEST_RING_MIN_RADIUS_PX) * 0.1,
      );
      expect(later[0].args[2]).toBeCloseTo(
        CONTEST_RING_MIN_RADIUS_PX +
          (CONTEST_RING_MAX_RADIUS_PX - CONTEST_RING_MIN_RADIUS_PX) * 0.4,
      );
      expect(CONTEST_RING_MIN_RADIUS_PX).toBe(9);
      expect(CONTEST_RING_MAX_RADIUS_PX).toBe(24);
      expect(later[0].globalAlpha).toBeCloseTo(0.6);
    }
  });
});
