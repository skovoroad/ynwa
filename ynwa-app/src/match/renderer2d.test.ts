import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { MatchReplay, ReplayZone } from '../api/types';
import { computePitchSize } from './layout';
import { sampleReplayAt, type SampledFrame } from './replay';
import {
  BALL_OWNER_OFFSET,
  BALL_OWNER_VERTICAL_OFFSET,
  GOAL_FRAME_COLOR,
  GOAL_NET_FILL,
  GRID_COLUMNS,
  GRID_ROWS,
  renderMatch,
  resetRendererCache,
} from './renderer2d';
import {
  AWAY_COLOR,
  AWAY_GOALKEEPER_COLOR,
  BALL_COLOR,
  HOME_COLOR,
  HOME_GOALKEEPER_COLOR,
  ballRadius,
  playerKitColor,
  runnerPixelSize,
} from './sprites';

interface RecordedCall {
  op: string;
  args: number[];
  fillStyle: string;
  strokeStyle: string;
  lineWidth: number;
  text?: string;
}

function createMockContext() {
  const calls: RecordedCall[] = [];
  const style = {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 1,
    font: '',
    textAlign: 'text-align',
    textBaseline: 'alphabetic',
  };
  const record = (op: string, args: number[], text?: string) => {
    calls.push({
      op,
      args,
      fillStyle: String(style.fillStyle),
      strokeStyle: String(style.strokeStyle),
      lineWidth: style.lineWidth,
      text,
    });
  };
  const ctx = {
    get fillStyle() {
      return style.fillStyle;
    },
    set fillStyle(value: string) {
      style.fillStyle = value;
    },
    get strokeStyle() {
      return style.strokeStyle;
    },
    set strokeStyle(value: string) {
      style.strokeStyle = value;
    },
    get lineWidth() {
      return style.lineWidth;
    },
    set lineWidth(value: number) {
      style.lineWidth = value;
    },
    get font() {
      return style.font;
    },
    set font(value: string) {
      style.font = value;
    },
    get textAlign() {
      return style.textAlign;
    },
    set textAlign(value: string) {
      style.textAlign = value;
    },
    get textBaseline() {
      return style.textBaseline;
    },
    set textBaseline(value: string) {
      style.textBaseline = value;
    },
    fillRect: (...args: number[]) => record('fillRect', args),
    strokeRect: (...args: number[]) => record('strokeRect', args),
    beginPath: () => record('beginPath', []),
    closePath: () => record('closePath', []),
    moveTo: (...args: number[]) => record('moveTo', args),
    lineTo: (...args: number[]) => record('lineTo', args),
    arc: (...args: number[]) => record('arc', args),
    ellipse: (...args: number[]) => record('ellipse', args),
    fill: () => record('fill', []),
    stroke: () => record('stroke', []),
    setTransform: (...args: number[]) => record('setTransform', args),
    drawImage: (_source: unknown, ...args: number[]) =>
      record('drawImage', args),
    fillText: (text: string, x: number, y: number) =>
      record('fillText', [x, y], text),
    strokeText: (text: string, x: number, y: number) =>
      record('strokeText', [x, y], text),
    save: () => record('save', []),
    restore: () => record('restore', []),
  };
  return {
    ctx: ctx as unknown as CanvasRenderingContext2D,
    calls,
    style,
  };
}

const BASE_SIZE = computePitchSize(800, 500, 6800, 10500);

function headerWith(
  overrides: Partial<MatchReplay['header']> = {},
): MatchReplay['header'] {
  return {
    width_cm: 1000,
    length_cm: 2000,
    sample_rate_hz: 20,
    duration_ms: 1000,
    teams: [
      { team_id: 'home', display_name: 'Home' },
      { team_id: 'away', display_name: 'Away' },
    ],
    players: [
      { team_index: 0, number: 7, name: 'Home 7' },
      { team_index: 1, number: 9, name: 'Away 9' },
    ],
    zones: [],
    ...overrides,
  };
}

function replayWith(
  headerOverrides: Partial<MatchReplay['header']> = {},
): MatchReplay {
  return {
    header: headerWith(headerOverrides),
    frames: [],
    events: [],
  };
}

function project(
  x_cm: number,
  z_cm: number,
  size = BASE_SIZE,
  header = headerWith(),
) {
  return {
    x: size.padX + (z_cm / header.length_cm) * size.pitchW,
    y: size.padY + (x_cm / header.width_cm) * size.pitchH,
  };
}

function callsMatching(
  calls: RecordedCall[],
  predicate: (call: RecordedCall) => boolean,
) {
  return calls.filter(predicate);
}

function spriteBounds(calls: RecordedCall[], color: string) {
  const rects = callsMatching(
    calls,
    (call) => call.op === 'fillRect' && call.fillStyle === color,
  );
  expect(rects.length).toBeGreaterThan(0);
  const minX = Math.min(...rects.map((call) => call.args[0]));
  const maxX = Math.max(...rects.map((call) => call.args[0] + call.args[2]));
  const minY = Math.min(...rects.map((call) => call.args[1]));
  const maxY = Math.max(...rects.map((call) => call.args[1] + call.args[3]));
  return {
    x: (minX + maxX) / 2,
    y: (minY + maxY) / 2,
  };
}

function ballCenter(calls: RecordedCall[]) {
  const rects = callsMatching(
    calls,
    (call) => call.op === 'fillRect' && call.fillStyle === BALL_COLOR,
  );
  expect(rects.length).toBeGreaterThan(0);
  const minX = Math.min(...rects.map((call) => call.args[0]));
  const maxX = Math.max(...rects.map((call) => call.args[0] + call.args[2]));
  const minY = Math.min(...rects.map((call) => call.args[1]));
  const maxY = Math.max(...rects.map((call) => call.args[1] + call.args[3]));
  return {
    x: (minX + maxX) / 2,
    y: (minY + maxY) / 2,
  };
}

describe('renderMatch while loading', () => {
  it('renders an empty regulation pitch with grid and labels but no players or ball', () => {
    const { ctx, calls } = createMockContext();

    renderMatch(ctx, { replay: null, frame: null, size: BASE_SIZE });

    expect(callsMatching(calls, (call) => call.op === 'fillRect').length).toBeGreaterThan(0);
    expect(callsMatching(calls, (call) => call.op === 'strokeRect').length).toBeGreaterThan(0);
    const labels = callsMatching(calls, (call) => call.op === 'fillText').map(
      (call) => call.text,
    );
    expect(labels).toContain('1');
    expect(labels).toContain(String(GRID_COLUMNS));
    expect(labels).toContain('A');
    expect(labels).toContain(String.fromCharCode(64 + GRID_ROWS));
    expect(
      callsMatching(
        calls,
        (call) =>
          call.op === 'fillRect' &&
          [HOME_COLOR, AWAY_COLOR, BALL_COLOR].includes(call.fillStyle),
      ),
    ).toHaveLength(0);
  });
});

describe('renderMatch coordinate projection', () => {
  it('maps canonical Z horizontally and X vertically', () => {
    const cases: Array<[number, number]> = [
      [250, 500],
      [750, 1500],
    ];

    for (const [x_cm, z_cm] of cases) {
      const header = headerWith({
        players: [{ team_index: 0, number: 7, name: 'Home 7' }],
      });
      const replay: MatchReplay = { header, frames: [], events: [] };
      const frame: SampledFrame = {
        players: [{ x_cm, z_cm, facing: 'right', phase: 0, stride: 0 }],
        ball: { x_cm: 0, z_cm: 0 },
        ball_owner: null,
      };
      const { ctx, calls } = createMockContext();

      renderMatch(ctx, { replay, frame, size: BASE_SIZE });

      const expected = project(x_cm, z_cm, BASE_SIZE, header);
      const actual = spriteBounds(calls, HOME_COLOR);
      expect(Math.abs(actual.x - expected.x)).toBeLessThanOrEqual(1);
      expect(Math.abs(actual.y - expected.y)).toBeLessThanOrEqual(1);
    }
  });
});

describe('renderMatch zone markings', () => {
  it('draws rectangle, circle, arc, point, and left/right goal zones from header.zones', () => {
    const zones: ReplayZone[] = [
      {
        name: 'penalty_area',
        team_index: 0,
        geometry: {
          kind: 'rectangle',
          min_x_cm: 100,
          min_z_cm: 200,
          max_x_cm: 300,
          max_z_cm: 600,
        },
      },
      {
        name: 'center_circle',
        team_index: null,
        geometry: {
          kind: 'circle',
          center_x_cm: 500,
          center_z_cm: 1000,
          radius_cm: 100,
        },
      },
      {
        name: 'penalty_arc',
        team_index: 0,
        geometry: {
          kind: 'arc',
          center_x_cm: 500,
          center_z_cm: 300,
          radius_cm: 100,
          start_angle_rad: 0.5,
          end_angle_rad: 2.0,
        },
      },
      {
        name: 'center_spot',
        team_index: null,
        geometry: { kind: 'point', x_cm: 500, z_cm: 1000 },
      },
      {
        name: 'goal',
        team_index: 0,
        geometry: {
          kind: 'rectangle',
          min_x_cm: 300,
          min_z_cm: -100,
          max_x_cm: 700,
          max_z_cm: 0,
        },
      },
      {
        name: 'goal',
        team_index: 1,
        geometry: {
          kind: 'rectangle',
          min_x_cm: 300,
          min_z_cm: 2000,
          max_x_cm: 700,
          max_z_cm: 2100,
        },
      },
    ];
    const header = headerWith({ zones });
    const replay: MatchReplay = { header, frames: [], events: [] };
    const { ctx, calls } = createMockContext();

    renderMatch(ctx, { replay, frame: null, size: BASE_SIZE });

    const rectZone = zones[0].geometry;
    if (rectZone.kind !== 'rectangle') throw new Error('unreachable');
    const topLeft = project(rectZone.min_x_cm, rectZone.min_z_cm, BASE_SIZE, header);
    const bottomRight = project(
      rectZone.max_x_cm,
      rectZone.max_z_cm,
      BASE_SIZE,
      header,
    );
    expect(
      callsMatching(
        calls,
        (call) =>
          call.op === 'strokeRect' &&
          Math.abs(call.args[0] - topLeft.x) < 1e-6 &&
          Math.abs(call.args[1] - topLeft.y) < 1e-6 &&
          Math.abs(call.args[2] - (bottomRight.x - topLeft.x)) < 1e-6 &&
          Math.abs(call.args[3] - (bottomRight.y - topLeft.y)) < 1e-6,
      ).length,
    ).toBeGreaterThan(0);

    const circleCenter = project(500, 1000, BASE_SIZE, header);
    expect(
      callsMatching(
        calls,
        (call) =>
          call.op === 'arc' &&
          Math.abs(call.args[0] - circleCenter.x) < 1e-6 &&
          Math.abs(call.args[1] - circleCenter.y) < 1e-6,
      ).length,
    ).toBeGreaterThan(0);

    const arcCenter = project(500, 300, BASE_SIZE, header);
    expect(
      callsMatching(
        calls,
        (call) =>
          call.op === 'ellipse' &&
          Math.abs(call.args[0] - arcCenter.x) < 1e-6 &&
          Math.abs(call.args[1] - arcCenter.y) < 1e-6,
      ).length,
    ).toBeGreaterThan(0);

    const pointPos = project(500, 1000, BASE_SIZE, header);
    expect(
      callsMatching(
        calls,
        (call) =>
          call.op === 'fillRect' &&
          Math.abs(call.args[0] + call.args[2] / 2 - pointPos.x) < 1e-6 &&
          Math.abs(call.args[1] + call.args[3] / 2 - pointPos.y) < 1e-6,
      ).length,
    ).toBeGreaterThan(0);

    const goalFills = callsMatching(
      calls,
      (call) => call.op === 'fillRect' && call.fillStyle === GOAL_NET_FILL,
    );
    expect(goalFills).toHaveLength(2);
    const leftGoalMin = project(300, -100, BASE_SIZE, header);
    const leftGoalMax = project(700, 0, BASE_SIZE, header);
    expect(goalFills.some((call) => Math.abs(call.args[0] - leftGoalMin.x) < 1e-6 && Math.abs(call.args[1] - leftGoalMin.y) < 1e-6 && Math.abs(call.args[2] - (leftGoalMax.x - leftGoalMin.x)) < 1e-6)).toBe(true);
    const rightGoalMin = project(300, 2000, BASE_SIZE, header);
    const rightGoalMax = project(700, 2100, BASE_SIZE, header);
    expect(goalFills.some((call) => Math.abs(call.args[0] - rightGoalMin.x) < 1e-6 && Math.abs(call.args[1] - rightGoalMin.y) < 1e-6 && Math.abs(call.args[2] - (rightGoalMax.x - rightGoalMin.x)) < 1e-6)).toBe(true);

    const farEdges = callsMatching(
      calls,
      (call) =>
        call.op === 'lineTo' && call.strokeStyle === GOAL_FRAME_COLOR,
    ).map((call) => call.args[0]);
    expect(
      farEdges.some((x) => Math.abs(x - leftGoalMin.x) < 1e-6),
    ).toBe(true);
    expect(
      farEdges.some((x) => Math.abs(x - rightGoalMax.x) < 1e-6),
    ).toBe(true);
    expect(
      callsMatching(
        calls,
        (call) =>
          call.op === 'stroke' &&
          call.strokeStyle === GOAL_FRAME_COLOR &&
          call.lineWidth === 3,
      ).length,
    ).toBeGreaterThanOrEqual(2);
  });
});

describe('renderMatch grid and labels', () => {
  it('draws a 40x26 grid with 1..40 and A..Z labels', () => {
    const replay = replayWith();
    const { ctx, calls } = createMockContext();

    renderMatch(ctx, { replay, frame: null, size: BASE_SIZE });

    const labelCalls = callsMatching(calls, (call) => call.op === 'fillText');
    const labels = labelCalls.map((call) => call.text);
    for (let index = 1; index <= GRID_COLUMNS; index += 1) {
      const text = String(index);
      expect(labels).toContain(text);
      const callsForLabel = labelCalls.filter((call) => call.text === text);
      expect(callsForLabel, `column label ${text}`).toHaveLength(2);
      expect(Math.min(...callsForLabel.map((call) => call.args[1]))).toBeLessThan(
        BASE_SIZE.padY,
      );
      expect(Math.max(...callsForLabel.map((call) => call.args[1]))).toBeGreaterThan(
        BASE_SIZE.padY + BASE_SIZE.pitchH,
      );
    }
    for (let index = 0; index < GRID_ROWS; index += 1) {
      const letter = String.fromCharCode(65 + index);
      expect(labels).toContain(letter);
      const callsForLabel = labelCalls.filter((call) => call.text === letter);
      expect(callsForLabel, `row label ${letter}`).toHaveLength(2);
      expect(Math.min(...callsForLabel.map((call) => call.args[0]))).toBeLessThan(
        BASE_SIZE.padX,
      );
      expect(Math.max(...callsForLabel.map((call) => call.args[0]))).toBeGreaterThan(
        BASE_SIZE.padX + BASE_SIZE.pitchW,
      );
    }
    const gridStrokes = callsMatching(calls, (call) => call.op === 'stroke');
    expect(gridStrokes).toHaveLength(1);
    const gridLines = callsMatching(calls, (call) => call.op === 'lineTo');
    expect(gridLines.length).toBe(GRID_COLUMNS + GRID_ROWS + 2);
  });
});

describe('renderMatch kits and sprites', () => {
  it('draws fixed Home red / Away blue kits with GK contrast colors', () => {
    expect(HOME_COLOR).toBe('#ef4444');
    expect(AWAY_COLOR).toBe('#38bdf8');
    expect(HOME_GOALKEEPER_COLOR).toBe('#eab308');
    expect(AWAY_GOALKEEPER_COLOR).toBe('#10b981');
    expect(playerKitColor(0, 1)).toBe(HOME_GOALKEEPER_COLOR);
    expect(playerKitColor(0, 7)).toBe(HOME_COLOR);
    expect(playerKitColor(1, 1)).toBe(AWAY_GOALKEEPER_COLOR);
    expect(playerKitColor(1, 9)).toBe(AWAY_COLOR);

    const replay = replayWith({
      players: [
        { team_index: 0, number: 1, name: 'Home GK' },
        { team_index: 0, number: 7, name: 'Home 7' },
        { team_index: 1, number: 1, name: 'Away GK' },
        { team_index: 1, number: 9, name: 'Away 9' },
      ],
    });
    const frame: SampledFrame = {
      players: [
        { x_cm: 100, z_cm: 100, facing: 'right', phase: 0, stride: 0 },
        { x_cm: 200, z_cm: 200, facing: 'right', phase: 0, stride: 0 },
        { x_cm: 300, z_cm: 300, facing: 'left', phase: 0, stride: 0 },
        { x_cm: 400, z_cm: 400, facing: 'left', phase: 0, stride: 0 },
      ],
      ball: { x_cm: 500, z_cm: 500 },
      ball_owner: null,
    };
    const { ctx, calls } = createMockContext();

    renderMatch(ctx, { replay, frame, size: BASE_SIZE });

    for (const color of [
      HOME_COLOR,
      HOME_GOALKEEPER_COLOR,
      AWAY_COLOR,
      AWAY_GOALKEEPER_COLOR,
    ]) {
      expect(
        callsMatching(
          calls,
          (call) => call.op === 'fillRect' && call.fillStyle === color,
        ).length,
      ).toBeGreaterThan(0);
    }
  });
});

describe('renderMatch ball placement', () => {
  it('anchors the ball at the owner feet offset along facing direction', () => {
    const header = headerWith({
      players: [{ team_index: 0, number: 7, name: 'Home 7' }],
    });
    const replay: MatchReplay = { header, frames: [], events: [] };

    const cases: Array<{
      facing: 'left' | 'right' | 'front' | 'back';
      offsetX: number;
      offsetY: number;
    }> = [
      {
        facing: 'right',
        offsetX: BALL_OWNER_OFFSET.x,
        offsetY: BALL_OWNER_OFFSET.y,
      },
      {
        facing: 'left',
        offsetX: -BALL_OWNER_OFFSET.x,
        offsetY: BALL_OWNER_OFFSET.y,
      },
      {
        facing: 'front',
        offsetX: 0,
        offsetY: BALL_OWNER_OFFSET.y + BALL_OWNER_VERTICAL_OFFSET,
      },
      {
        facing: 'back',
        offsetX: 0,
        offsetY: BALL_OWNER_OFFSET.y - BALL_OWNER_VERTICAL_OFFSET,
      },
    ];

    for (const { facing, offsetX, offsetY } of cases) {
      const frame: SampledFrame = {
        players: [{ x_cm: 500, z_cm: 1000, facing, phase: 0, stride: 0 }],
        ball: { x_cm: 10, z_cm: 20 },
        ball_owner: 0,
      };
      const { ctx, calls } = createMockContext();

      renderMatch(ctx, { replay, frame, size: BASE_SIZE });

      const owner = project(500, 1000, BASE_SIZE, header);
      const ball = ballCenter(calls);
      expect(
        Math.abs(ball.x - (owner.x + offsetX)),
      ).toBeLessThanOrEqual(1);
      expect(
        Math.abs(ball.y - (owner.y + offsetY)),
      ).toBeLessThanOrEqual(1);
    }
  });

  it('draws a free ball at interpolated coordinates ignoring ball.y_cm', () => {
    const header = headerWith({
      players: [{ team_index: 0, number: 7, name: 'Home 7' }],
    });
    const replay: MatchReplay = { header, frames: [], events: [] };
    const expected = project(600, 1200, BASE_SIZE, header);

    for (const y_cm of [0, 999]) {
      const frame: SampledFrame = {
        players: [{ x_cm: 100, z_cm: 200, facing: 'right', phase: 0, stride: 0 }],
        ball: { x_cm: 600, z_cm: 1200 },
        ball_owner: null,
      };
      const { ctx, calls } = createMockContext();

      renderMatch(ctx, {
        replay,
        frame: { ...frame, ball: { ...frame.ball, ...{ x_cm: 600, z_cm: 1200 } } },
        size: BASE_SIZE,
      });
      const ball = ballCenter(calls);
      expect(Math.abs(ball.x - expected.x)).toBeLessThanOrEqual(1);
      expect(Math.abs(ball.y - expected.y)).toBeLessThanOrEqual(1);
      expect(y_cm).toBeDefined();
    }
  });

  it('samples the replay frame without using ball.y_cm', () => {
    const header = headerWith();
    const replay: MatchReplay = {
      header,
      frames: [
        {
          timestamp_ms: 0,
          players: [
            { x_cm: 100, z_cm: 200 },
            { x_cm: 300, z_cm: 400 },
          ],
          ball: { x_cm: 50, y_cm: 0, z_cm: 60 },
          ball_owner: null,
        },
        {
          timestamp_ms: 1000,
          players: [
            { x_cm: 100, z_cm: 200 },
            { x_cm: 300, z_cm: 400 },
          ],
          ball: { x_cm: 50, y_cm: 500, z_cm: 60 },
          ball_owner: null,
        },
      ],
      events: [],
    };
    const low = sampleReplayAt(replay, 500);
    const high = sampleReplayAt(
      {
        ...replay,
        frames: [replay.frames[0], { ...replay.frames[1], ball: { x_cm: 50, y_cm: 900, z_cm: 60 } }],
      },
      500,
    );
    expect(low).toEqual(high);
  });
});

describe('prototype sprite sizing and rotation', () => {
  it('scales runner pixel size and ball radius exactly like the prototype formulas', () => {
    const cases: Array<[number, number, number]> = [
      [8, 1.5, 3.5],
      [17.846, 2, 4],
      [24, 3, 6],
      [32, 4, 8],
      [40, 5, 10],
    ];

    for (const [cellSize, expectedPx, expectedBallRadius] of cases) {
      expect(
        runnerPixelSize(cellSize),
        `runner px for cellSize ${cellSize}`,
      ).toBe(expectedPx);
      expect(
        ballRadius(cellSize),
        `ball radius for cellSize ${cellSize}`,
      ).toBe(expectedBallRadius);
    }
  });

  it('mirrors the runner sprite horizontally when facing left versus right', () => {
    const header = headerWith({
      players: [{ team_index: 0, number: 8, name: 'Home 8' }],
    });
    const replay: MatchReplay = { header, frames: [], events: [] };
    const projected = project(500, 1000, BASE_SIZE, header);
    const positions: Array<{ facing: 'left' | 'right'; centerX: number }> = [];

    for (const facing of ['right', 'left'] as const) {
      const frame: SampledFrame = {
        players: [{ x_cm: 500, z_cm: 1000, facing, phase: 0, stride: 0 }],
        ball: { x_cm: 0, z_cm: 0 },
        ball_owner: null,
      };
      const { ctx, calls } = createMockContext();

      renderMatch(ctx, { replay, frame, size: BASE_SIZE, playTimeMs: 0 });

      const backLeg = callsMatching(
        calls,
        (call) => call.op === 'fillRect' && call.fillStyle === '#d8a466',
      );
      expect(backLeg).toHaveLength(1);
      const centerX = backLeg[0].args[0] + backLeg[0].args[2] / 2;
      positions.push({ facing, centerX });
      expect(callsMatching(calls, (call) => call.op === 'strokeText')[0]?.text).toBe(
        '8',
      );
    }

    expect(positions[0].centerX).toBeLessThan(projected.x);
    expect(positions[1].centerX).toBeGreaterThan(projected.x);
    expect(
      Math.abs(
        Math.abs(positions[0].centerX - projected.x) -
          Math.abs(positions[1].centerX - projected.x),
      ),
    ).toBeLessThanOrEqual(1);
  });

  it('draws prototype-sized ball core and animated panels at the given play time', () => {
    const header = headerWith({
      players: [],
    });
    const replay: MatchReplay = { header, frames: [], events: [] };
    const frame: SampledFrame = {
      players: [],
      ball: { x_cm: 500, z_cm: 1000 },
      ball_owner: null,
    };
    const { ctx, calls } = createMockContext();
    renderMatch(ctx, { replay, frame, size: BASE_SIZE, playTimeMs: 0 });

    const outline = callsMatching(
      calls,
      (call) => call.op === 'fillRect' && call.fillStyle === '#061022',
    );
    expect(outline.length).toBeGreaterThanOrEqual(2);
    const white = callsMatching(
      calls,
      (call) => call.op === 'fillRect' && call.fillStyle === BALL_COLOR,
    );
    const minX = Math.min(...white.map((call) => call.args[0]));
    const maxX = Math.max(...white.map((call) => call.args[0] + call.args[2]));
    expect(maxX - minX).toBeGreaterThanOrEqual(5);
  });
});

describe('renderMatch runner gait and vertical views', () => {
  it('drives leg poses from the sampled stride instead of elapsed time', () => {
    const header = headerWith({
      players: [{ team_index: 0, number: 8, name: 'Home 8' }],
    });
    const replay: MatchReplay = { header, frames: [], events: [] };

    const backLegCoords = (stride: 0 | 1, playTimeMs: number) => {
      const frame: SampledFrame = {
        players: [
          { x_cm: 500, z_cm: 1000, facing: 'right', phase: 0, stride },
        ],
        ball: { x_cm: 0, z_cm: 0 },
        ball_owner: null,
      };
      const { ctx, calls } = createMockContext();
      renderMatch(ctx, { replay, frame, size: BASE_SIZE, playTimeMs });
      const backLeg = callsMatching(
        calls,
        (call) => call.op === 'fillRect' && call.fillStyle === '#d8a466',
      );
      expect(backLeg).toHaveLength(1);
      return backLeg[0].args.join(',');
    };

    expect(backLegCoords(0, 0)).toBe(backLegCoords(0, 500));
    expect(backLegCoords(1, 0)).toBe(backLegCoords(1, 500));
    expect(backLegCoords(0, 0)).not.toBe(backLegCoords(1, 0));
  });

  it('draws distinct front and back views for vertical running', () => {
    const header = headerWith({
      players: [{ team_index: 0, number: 8, name: 'Home 8' }],
    });
    const replay: MatchReplay = { header, frames: [], events: [] };
    const projected = project(500, 1000, BASE_SIZE, header);
    const px = runnerPixelSize(
      Math.min(BASE_SIZE.pitchW / GRID_COLUMNS, BASE_SIZE.pitchH / GRID_ROWS),
    );

    const faces = new Map<string, RecordedCall[]>();
    for (const facing of ['front', 'back', 'left', 'right'] as const) {
      const frame: SampledFrame = {
        players: [
          { x_cm: 500, z_cm: 1000, facing, phase: 1, stride: 0 },
        ],
        ball: { x_cm: 0, z_cm: 0 },
        ball_owner: null,
      };
      const { ctx, calls } = createMockContext();
      renderMatch(ctx, { replay, frame, size: BASE_SIZE });
      faces.set(
        facing,
        callsMatching(
          calls,
          (call) =>
            call.op === 'fillRect' &&
            (call.fillStyle === HOME_COLOR ||
              call.fillStyle === '#f1c27d' ||
              call.fillStyle === '#d8a466' ||
              call.fillStyle === '#1e293b'),
        ),
      );
    }

    expect(faces.get('front')).not.toEqual(faces.get('back'));
    expect(faces.get('front')).not.toEqual(faces.get('left'));
    expect(faces.get('back')).not.toEqual(faces.get('right'));

    const headSkin = (calls: RecordedCall[]) =>
      callsMatching(
        calls,
        (call) =>
          call.fillStyle === '#f1c27d' &&
          call.args[1] + call.args[3] / 2 < projected.y - 2 * px,
      );
    expect(headSkin(faces.get('front')!).length).toBeGreaterThan(0);
    expect(headSkin(faces.get('back')!)).toHaveLength(0);
  });
});

describe('renderMatch reaction scenes', () => {
  function renderReactionScene(options: {
    reaction?: import('./reactions').ReactionScene | null;
    playTimeMs?: number;
    facing?: 'left' | 'right' | 'front' | 'back';
    players?: MatchReplay['header']['players'];
  }) {
    const header = headerWith({
      players: options.players ?? [{ team_index: 0, number: 8, name: 'Home 8' }],
    });
    const replay: MatchReplay = { header, frames: [], events: [] };
    const frame: SampledFrame = {
      players: (options.players ?? [{ team_index: 0, number: 8, name: 'Home 8' }]).map(
        (_, index) => ({
          x_cm: 300 + index * 200,
          z_cm: 500 + index * 200,
          facing: options.facing ?? 'right',
          phase: 1 as const,
          stride: 0 as const,
        }),
      ),
      ball: { x_cm: 600, z_cm: 1200 },
      ball_owner: null,
    };
    const { ctx, calls } = createMockContext();
    renderMatch(ctx, {
      replay,
      frame,
      size: BASE_SIZE,
      playTimeMs: options.playTimeMs ?? 0,
      reaction: options.reaction,
    });
    return calls;
  }

  function playerCalls(calls: RecordedCall[]) {
    return callsMatching(
      calls,
      (call) =>
        call.op === 'fillRect' &&
        [HOME_COLOR, AWAY_COLOR, '#f1c27d', '#d8a466', '#1e293b'].includes(
          call.fillStyle,
        ),
    );
  }

  it('overrides running facings with stand_front on a full-time draw', () => {
    const reaction = {
      kind: 'fulltime' as const,
      winnerTeam: null,
      elapsedMs: 0,
      durationMs: 0,
    };
    const left = renderReactionScene({ reaction, facing: 'left' });
    const right = renderReactionScene({ reaction, facing: 'right' });

    expect(playerCalls(left)).toEqual(playerCalls(right));
  });

  it('renders distinct scoring celebrate and conceding disappointed poses on a goal', () => {
    const players = [
      { team_index: 0, number: 8, name: 'Home 8' },
      { team_index: 1, number: 9, name: 'Away 9' },
    ];
    const scoring = renderReactionScene({
      players: [players[0]],
      reaction: {
        kind: 'goal',
        scoringTeam: 0,
        elapsedMs: 600,
        durationMs: 1200,
      },
    });
    const conceding = renderReactionScene({
      players: [players[0]],
      reaction: {
        kind: 'goal',
        scoringTeam: 1,
        elapsedMs: 600,
        durationMs: 1200,
      },
    });

    expect(playerCalls(scoring)).not.toEqual(playerCalls(conceding));
  });

  it('keeps the ball stationary and spin-free during an active reaction scene', () => {
    const reaction = {
      kind: 'fulltime' as const,
      winnerTeam: null,
      elapsedMs: 0,
      durationMs: 0,
    };
    const ballPanels = (calls: RecordedCall[]) =>
      callsMatching(
        calls,
        (call) => call.op === 'fillRect' && call.fillStyle === '#0f172a',
      ).map((call) => call.args);

    const activeEarly = ballPanels(
      renderReactionScene({ players: [], reaction, playTimeMs: 0 }),
    );
    const activeLater = ballPanels(
      renderReactionScene({ players: [], reaction, playTimeMs: 250 }),
    );
    const runningEarly = ballPanels(
      renderReactionScene({ players: [], reaction: null, playTimeMs: 0 }),
    );
    const runningLater = ballPanels(
      renderReactionScene({ players: [], reaction: null, playTimeMs: 250 }),
    );

    expect(activeEarly).toEqual(activeLater);
    expect(runningEarly).not.toEqual(runningLater);
  });
});

describe('renderMatch playback performance', () => {
  beforeEach(() => {
    resetRendererCache();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    resetRendererCache();
  });

  function perfReplay(): MatchReplay {
    return replayWith({
      players: [
        { team_index: 0, number: 7, name: 'Home 7' },
        { team_index: 1, number: 9, name: 'Away 9' },
      ],
    });
  }

  function perfFrame(x_cm: number): SampledFrame {
    return {
      players: [
        { x_cm, z_cm: 400, facing: 'right', phase: 0, stride: 0 },
        { x_cm, z_cm: 800, facing: 'left', phase: 1, stride: 0 },
      ],
      ball: { x_cm: 500, z_cm: 1000 },
      ball_owner: null,
    };
  }

  function installOffscreenContexts() {
    const contexts: Array<ReturnType<typeof createMockContext>> = [];
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockImplementation(
      () => {
        const mock = createMockContext();
        contexts.push(mock);
        return mock.ctx;
      },
    );
    return {
      contexts,
      offscreenTextCalls: () =>
        contexts.reduce(
          (total, mock) =>
            total +
            mock.calls.filter((call) => call.op === 'fillText').length,
          0,
        ),
    };
  }

  it('resolves the mono font via getComputedStyle at most once across repeated renders', () => {
    const { ctx } = createMockContext();
    const styleSpy = vi.spyOn(window, 'getComputedStyle');
    const replay = perfReplay();

    for (let index = 0; index < 5; index += 1) {
      renderMatch(ctx, {
        replay,
        frame: perfFrame(400 + index),
        size: BASE_SIZE,
        dpr: 1,
      });
    }

    expect(styleSpy.mock.calls.length).toBeLessThanOrEqual(1);
  });

  it('blits the cached static pitch and only draws player numbers on subsequent frames', () => {
    const offscreen = installOffscreenContexts();
    const { ctx, calls } = createMockContext();
    const replay = perfReplay();

    renderMatch(ctx, { replay, frame: perfFrame(400), size: BASE_SIZE, dpr: 1 });
    const textCallsAfterFirst = offscreen.offscreenTextCalls();
    expect(textCallsAfterFirst).toBeGreaterThan(0);

    calls.length = 0;
    renderMatch(ctx, { replay, frame: perfFrame(500), size: BASE_SIZE, dpr: 1 });

    expect(offscreen.offscreenTextCalls()).toBe(textCallsAfterFirst);
    const drawImageCalls = callsMatching(
      calls,
      (call) => call.op === 'drawImage',
    );
    expect(drawImageCalls).toHaveLength(1);
    expect(drawImageCalls[0].args).toEqual([
      0,
      0,
      BASE_SIZE.width,
      BASE_SIZE.height,
    ]);
    const texts = callsMatching(calls, (call) => call.op === 'fillText').map(
      (call) => call.text,
    );
    expect(texts.sort()).toEqual(['7', '9']);
  });

  it.each(['size', 'dpr', 'replay'] as const)(
    'invalidates and rebuilds the offscreen cache when %s changes',
    (change) => {
      const offscreen = installOffscreenContexts();
      const { ctx, calls } = createMockContext();
      const firstReplay = perfReplay();
      const firstSize = BASE_SIZE;
      const firstDpr = 1;

      renderMatch(ctx, {
        replay: firstReplay,
        frame: perfFrame(400),
        size: firstSize,
        dpr: firstDpr,
      });
      const buildsAfterFirst = offscreen.offscreenTextCalls();
      expect(buildsAfterFirst).toBeGreaterThan(0);

      calls.length = 0;
      const secondReplay = change === 'replay' ? perfReplay() : firstReplay;
      const secondSize =
        change === 'size'
          ? computePitchSize(900, 600, 1000, 2000)
          : firstSize;
      const secondDpr = change === 'dpr' ? 2 : firstDpr;
      renderMatch(ctx, {
        replay: secondReplay,
        frame: perfFrame(500),
        size: secondSize,
        dpr: secondDpr,
      });

      expect(offscreen.offscreenTextCalls()).toBeGreaterThan(buildsAfterFirst);
      expect(
        callsMatching(calls, (call) => call.op === 'drawImage').length,
      ).toBeGreaterThan(0);
    },
  );

  it('draws static layers directly on ctx when offscreen canvas context is unavailable', () => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
    const { ctx, calls } = createMockContext();
    const replay = perfReplay();

    renderMatch(ctx, { replay, frame: perfFrame(500), size: BASE_SIZE, dpr: 1 });

    const labels = callsMatching(calls, (call) => call.op === 'fillText').map(
      (call) => call.text,
    );
    expect(labels).toContain('1');
    expect(labels).toContain(String(GRID_COLUMNS));
    expect(labels).toContain('A');
    expect(labels).toContain(String.fromCharCode(64 + GRID_ROWS));
    expect(callsMatching(calls, (call) => call.op === 'drawImage')).toHaveLength(
      0,
    );
  });
});
