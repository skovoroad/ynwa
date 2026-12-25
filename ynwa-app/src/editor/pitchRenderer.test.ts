import { describe, expect, it } from 'vitest';
import type { PlayerHandlers, TeamDetails, TeamPlayer } from '../api/types';
import {
  PITCH_MODES,
  SET_PIECE_KEYS,
  formatGridCell,
  parseGridCell,
  type GridCell,
  type PitchMode,
  type SetPieceKey,
} from './pitchModel';
import {
  PITCH_PAD_BOTTOM,
  PITCH_PAD_LEFT,
  PITCH_PAD_RIGHT,
  PITCH_PAD_TOP,
  cellToPx,
  computePitchMetrics,
  drawTacticalPitch,
  hitTestPitchMarker,
  pxToCell,
  type PitchMetrics,
} from './pitchRenderer';

function makeHandlers(): PlayerHandlers {
  return {
    i_have_ball: 'decision: stop',
    ball_is_free: 'decision: stop',
    team_has_ball: 'decision: stop',
    opponent_has_ball: 'decision: stop',
    i_have_set_piece: 'decision: stop',
    team_has_set_piece: 'decision: stop',
    opponent_has_set_piece: 'decision: stop',
  };
}

function makePlayers(onBallKey?: SetPieceKey): TeamPlayer[] {
  return Array.from({ length: 11 }, (_, index) => {
    const number = index + 1;
    const cell = formatGridCell({ c: number + 2, r: number * 3 });
    return {
      number,
      name: `Player ${number}`,
      static_attributes: {
        reaction_rate: 50,
        speed_rate: 50,
        tackle_rate: 50,
        shot_power: 50,
        shot_accuracy: 50,
      },
      play_positions: {
        basic: cell,
        attack: formatGridCell({ c: number + 3, r: number * 3 + 2 }),
        defence: formatGridCell({ c: number + 1, r: number * 2 + 1 }),
      },
      set_piece_positions: Object.fromEntries(
        SET_PIECE_KEYS.map((key) => [
          key,
          key === onBallKey && number === 10
            ? 'on_ball'
            : formatGridCell({ c: number + 1, r: number * 2 + number }),
        ]),
      ),
      handlers: makeHandlers(),
    };
  });
}

function makeTeam(onBallKey?: SetPieceKey): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    preamble: '',
    players: makePlayers(onBallKey),
  };
}

function modeById(id: string): PitchMode {
  const mode = PITCH_MODES.find((candidate) => candidate.id === id);
  if (!mode) {
    throw new Error(`Unknown mode ${id}`);
  }
  return mode;
}

interface RecordedCall {
  op: string;
  args: number[];
  fillStyle: string;
  strokeStyle: string;
  lineWidth: number;
  font: string;
  text?: string;
}

function createMockContext() {
  const calls: RecordedCall[] = [];
  const style = {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 1,
    font: '',
    textAlign: 'center',
    textBaseline: 'middle',
  };
  const record = (op: string, args: number[], text?: string) => {
    calls.push({
      op,
      args,
      fillStyle: String(style.fillStyle),
      strokeStyle: String(style.strokeStyle),
      lineWidth: style.lineWidth,
      font: style.font,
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
    clearRect: (...args: number[]) => record('clearRect', args),
    beginPath: () => record('beginPath', []),
    closePath: () => record('closePath', []),
    moveTo: (...args: number[]) => record('moveTo', args),
    lineTo: (...args: number[]) => record('lineTo', args),
    arc: (...args: number[]) => record('arc', args),
    ellipse: (...args: number[]) => record('ellipse', args),
    fill: () => record('fill', []),
    stroke: () => record('stroke', []),
    fillText: (text: string, x: number, y: number) =>
      record('fillText', [x, y], text),
    save: () => record('save', []),
    restore: () => record('restore', []),
  };
  return { ctx: ctx as unknown as CanvasRenderingContext2D, calls };
}

function metrics(): PitchMetrics {
  const result = computePitchMetrics(400, 620, 2);
  if (!result) {
    throw new Error('Expected metrics');
  }
  return result;
}

function boldLabels(calls: RecordedCall[]): RecordedCall[] {
  return calls.filter(
    (call) => call.op === 'fillText' && call.font.startsWith('700 '),
  );
}

describe('pitch geometry', () => {
  it('computes integer square cell metrics and returns null for zero-size containers', () => {
    expect(computePitchMetrics(0, 500, 1)).toBeNull();
    expect(computePitchMetrics(500, 0, 1)).toBeNull();
    expect(computePitchMetrics(0, 0, 1)).toBeNull();

    const result = computePitchMetrics(400, 620, 2)!;
    expect(result).not.toBeNull();
    expect(Number.isInteger(result.cell)).toBe(true);
    expect(result.cell).toBeGreaterThanOrEqual(1);
    expect(result.dpr).toBe(2);
    expect(result.width).toBe(result.padL + result.cell * 26 + result.padR);
    expect(result.height).toBe(result.padT + result.cell * 40 + result.padB);
  });

  it('round-trips cellToPx and pxToCell across the grid', () => {
    const m = metrics();
    const cells: GridCell[] = [
      { c: 1, r: 1 },
      { c: 13, r: 20 },
      { c: 26, r: 40 },
      { c: 7, r: 24 },
    ];
    for (const cell of cells) {
      const point = cellToPx(m, cell.c, cell.r);
      expect(pxToCell(m, point.x, point.y)).toEqual(cell);
    }
  });

  it('clamps pxToCell outside canvas bounds', () => {
    const m = metrics();
    expect(pxToCell(m, -500, -500)).toEqual({ c: 1, r: 40 });
    expect(pxToCell(m, 10000, 10000)).toEqual({ c: 26, r: 1 });
  });
});

describe('hitTestPitchMarker', () => {
  const m = metrics();

  function teamWith(cells: Record<number, GridCell>): TeamDetails {
    return {
      team_id: 't',
      display_name: 'T',
      skill_budget: 500,
      preamble: '',
      players: [
        {
          number: 1,
          name: 'P1',
          static_attributes: {
            reaction_rate: 1,
            speed_rate: 1,
            tackle_rate: 1,
            shot_power: 1,
            shot_accuracy: 1,
          },
          play_positions: {
            basic: formatGridCell(cells[1] ?? { c: 1, r: 1 }),
            attack: 'Z40',
            defence: 'A40',
          },
          set_piece_positions: Object.fromEntries(
            SET_PIECE_KEYS.map((key) => [key, 'C5']),
          ),
          handlers: makeHandlers(),
        },
        {
          number: 9,
          name: 'P9',
          static_attributes: {
            reaction_rate: 1,
            speed_rate: 1,
            tackle_rate: 1,
            shot_power: 1,
            shot_accuracy: 1,
          },
          play_positions: {
            basic: formatGridCell(cells[9] ?? { c: 2, r: 2 }),
            attack: 'Z39',
            defence: 'A39',
          },
          set_piece_positions: Object.fromEntries(
            SET_PIECE_KEYS.map((key) => [key, 'D5']),
          ),
          handlers: makeHandlers(),
        },
      ],
    };
  }

  it('prefers the selected player over an overlapping unselected player', () => {
    const mode = modeById('play_attack');
    const team = teamWith({ 1: { c: 5, r: 5 }, 9: { c: 5, r: 5 } });
    const point = cellToPx(m, 5, 5);

    expect(hitTestPitchMarker(m, team, mode, 9, point.x, point.y)).toEqual({
      playerNumber: 9,
      field: 'basic',
    });
  });

  it('prefers the base marker over a co-located shifted ghost marker in pair modes', () => {
    const mode = modeById('play_attack');
    const team = teamWith({ 1: { c: 5, r: 5 }, 9: { c: 2, r: 2 } });
    team.players[0].play_positions.basic = 'E5';
    team.players[0].play_positions.attack = 'E5';
    const point = cellToPx(m, 5, 5);

    expect(hitTestPitchMarker(m, team, mode, 9, point.x, point.y)).toEqual({
      playerNumber: 1,
      field: 'basic',
    });
  });

  it('hits a separated shifted ghost marker in pair modes', () => {
    const mode = modeById('play_defence');
    const team = teamWith({ 1: { c: 5, r: 5 }, 9: { c: 2, r: 2 } });
    team.players[0].play_positions.defence = 'K30';
    const point = cellToPx(m, 11, 30);

    expect(hitTestPitchMarker(m, team, mode, 9, point.x, point.y)).toEqual({
      playerNumber: 1,
      field: 'defence',
    });
  });

  it('skips the on_ball taker on own set-piece modes', () => {
    const mode = modeById('kick_off_own') as PitchMode & {
      kind: 'set_piece';
      key: SetPieceKey;
    };
    const team = teamWith({ 1: { c: 5, r: 5 }, 9: { c: 2, r: 2 } });
    team.players[0].set_piece_positions[mode.key] = 'on_ball';
    team.players[1].set_piece_positions[mode.key] = 'D5';

    const point = cellToPx(m, 4, 5);
    expect(hitTestPitchMarker(m, team, mode, 9, point.x, point.y)).toEqual({
      playerNumber: 9,
      field: mode.key,
    });

    const elsewhere = cellToPx(m, 1, 1);
    expect(
      hitTestPitchMarker(m, team, mode, 9, elsewhere.x, elsewhere.y),
    ).toBeNull();
  });

  it('returns null on a miss outside the hit radius', () => {
    const mode = modeById('play_attack');
    const team = teamWith({ 1: { c: 5, r: 5 }, 9: { c: 2, r: 2 } });
    const far = cellToPx(m, 20, 35);

    expect(hitTestPitchMarker(m, team, mode, 9, far.x, far.y)).toBeNull();
  });
});

describe('drawTacticalPitch', () => {
  const m = metrics();

  it.each([
    ['play_attack', 'attack'],
    ['play_defence', 'defense'],
  ] as const)(
    'draws base markers, shifted ghost markers, and arrows for %s',
    (modeId, tone) => {
      const mode = modeById(modeId);
      expect(mode.tone).toBe(tone);
      const team = makeTeam();
      const { ctx, calls } = createMockContext();

      drawTacticalPitch(ctx, m, {
        team,
        mode,
        selectedPlayerNumber: 1,
        errorPlayerNumbers: new Set(),
        hoverCell: null,
      });

      const labels = boldLabels(calls);
      expect(labels).toHaveLength(22);
      const labelTexts = labels.map((label) => label.text);
      for (let number = 1; number <= 11; number += 1) {
        expect(labelTexts.filter((text) => text === String(number))).toHaveLength(
          2,
        );
      }
      expect(
        calls.some((call) => call.op === 'moveTo' || call.op === 'lineTo'),
      ).toBe(true);
      const selectedNumber = labels[labels.length - 1].text;
      expect(selectedNumber).toBe('1');
    },
  );

  it('draws 10 positional markers and a ball landmark in own set-piece modes', () => {
    const mode = modeById('kick_off_own');
    if (mode.kind !== 'set_piece') {
      throw new Error('Expected set-piece mode');
    }
    const team = makeTeam(mode.key);
    const { ctx, calls } = createMockContext();

    drawTacticalPitch(ctx, m, {
      team,
      mode,
      selectedPlayerNumber: 1,
      errorPlayerNumbers: new Set(),
      hoverCell: null,
    });

    const labels = boldLabels(calls).map((label) => label.text);
    expect(labels).toHaveLength(10);
    expect(labels).not.toContain('10');
    for (let number = 1; number <= 11; number += 1) {
      if (number === 10) {
        continue;
      }
      expect(labels).toContain(String(number));
    }

    const landmark = cellToPx(m, mode.ballLandmark.c, mode.ballLandmark.r);
    const ballArc = calls.find(
      (call) =>
        call.op === 'arc' &&
        Math.abs(call.args[0] - landmark.x) < 0.01 &&
        Math.abs(call.args[1] - landmark.y) < 0.01 &&
        call.fillStyle === '#ffffff',
    );
    expect(ballArc).toBeTruthy();
  });

  it('draws all 11 markers and a ball landmark in opp set-piece modes', () => {
    const mode = modeById('corner_opp_right');
    if (mode.kind !== 'set_piece') {
      throw new Error('Expected set-piece mode');
    }
    const team = makeTeam();
    const { ctx, calls } = createMockContext();

    drawTacticalPitch(ctx, m, {
      team,
      mode,
      selectedPlayerNumber: 5,
      errorPlayerNumbers: new Set(),
      hoverCell: null,
    });

    const labels = boldLabels(calls).map((label) => label.text);
    expect(labels).toHaveLength(11);
    for (let number = 1; number <= 11; number += 1) {
      expect(labels).toContain(String(number));
    }
    expect(labels[labels.length - 1]).toBe('5');

    const landmark = cellToPx(m, mode.ballLandmark.c, mode.ballLandmark.r);
    expect(
      calls.some(
        (call) =>
          call.op === 'arc' &&
          Math.abs(call.args[0] - landmark.x) < 0.01 &&
          Math.abs(call.args[1] - landmark.y) < 0.01 &&
          call.fillStyle === '#ffffff',
      ),
    ).toBe(true);
  });

  it('draws a hover crosshair at the hovered cell', () => {
    const mode = modeById('play_attack');
    const team = makeTeam();
    const { ctx, calls } = createMockContext();

    drawTacticalPitch(ctx, m, {
      team,
      mode,
      selectedPlayerNumber: 1,
      errorPlayerNumbers: new Set(),
      hoverCell: { c: 6, r: 7 },
    });

    const cellX = m.padL + (6 - 1) * m.cell;
    const cellY = m.padT + (40 - 7) * m.cell;
    expect(
      calls.some(
        (call) =>
          call.op === 'fillRect' &&
          call.fillStyle === 'rgba(16, 185, 129, 0.22)' &&
          Math.abs(call.args[0] - cellX) < 0.01 &&
          Math.abs(call.args[1] - cellY) < 0.01 &&
          call.args[2] === m.cell &&
          call.args[3] === m.cell,
      ),
    ).toBe(true);
  });

  it('draws compiler-error dots only for players with handler errors', () => {
    const mode = modeById('play_attack');
    const team = makeTeam();
    const { ctx, calls } = createMockContext();

    drawTacticalPitch(ctx, m, {
      team,
      mode,
      selectedPlayerNumber: 1,
      errorPlayerNumbers: new Set([3, 7]),
      hoverCell: null,
    });

    const errorDots = calls.filter(
      (call) => call.op === 'fillRect' && call.fillStyle === '#f87171',
    );
    expect(errorDots).toHaveLength(2);
  });
});

describe('pitchRenderer boundary and defensive branches', () => {
  const m = metrics();

  it.each<[string, number, number]>([
    ['negative width', -100, 620],
    ['negative height', 400, -100],
    ['zero usable width', PITCH_PAD_LEFT + PITCH_PAD_RIGHT, 620],
    ['zero usable height', 400, PITCH_PAD_TOP + PITCH_PAD_BOTTOM],
  ])('computePitchMetrics returns null for %s', (_label, width, height) => {
    expect(computePitchMetrics(width, height, 1)).toBeNull();
  });

  it.each([0, -2, Number.NaN])(
    'computePitchMetrics falls back to dpr 1 when dpr is %s',
    (dpr) => {
      const result = computePitchMetrics(400, 620, dpr)!;
      expect(result.dpr).toBe(1);
    },
  );

  it('pxToCell maps exact field corners and clamps just outside the field', () => {
    const m = metrics();
    const maxX = m.padL + m.cell * 26;
    const maxY = m.padT + m.cell * 40;

    expect(pxToCell(m, m.padL, m.padT)).toEqual({ c: 1, r: 40 });
    expect(pxToCell(m, maxX - 0.001, m.padT)).toEqual({ c: 26, r: 40 });
    expect(pxToCell(m, m.padL, maxY - 0.001)).toEqual({ c: 1, r: 1 });
    expect(pxToCell(m, maxX - 0.001, maxY - 0.001)).toEqual({
      c: 26,
      r: 1,
    });
    expect(pxToCell(m, m.padL - 1, m.padT - 1)).toEqual({ c: 1, r: 40 });
    expect(pxToCell(m, maxX + 1, maxY + 1)).toEqual({ c: 26, r: 1 });
  });

  it('hitTestPitchMarker skips players with missing or invalid cells', () => {
    const pairMode = modeById('play_attack');
    const pairTeam = makeTeam();
    pairTeam.players[0].play_positions.basic = '';
    pairTeam.players[0].play_positions.attack = 'not-a-cell';
    pairTeam.players[1].play_positions.basic = 'D5';
    pairTeam.players[1].play_positions.attack = 'A99';
    const d5 = cellToPx(m, 4, 5);

    expect(
      hitTestPitchMarker(m, pairTeam, pairMode, 99, d5.x, d5.y),
    ).toEqual({ playerNumber: 2, field: 'basic' });
    const far = cellToPx(m, 23, 37);
    expect(
      hitTestPitchMarker(m, pairTeam, pairMode, 99, far.x, far.y),
    ).toBeNull();

    const setPieceMode = modeById('kick_off_own');
    if (setPieceMode.kind !== 'set_piece') {
      throw new Error('Expected set-piece mode');
    }
    const setPieceTeam = makeTeam(setPieceMode.key);
    setPieceTeam.players[0].set_piece_positions[setPieceMode.key] = '';
    setPieceTeam.players[1].set_piece_positions[setPieceMode.key] = 'ZZ99';
    const drawnPoint = cellToPx(m, 4, 9);
    expect(
      hitTestPitchMarker(m, setPieceTeam, setPieceMode, 99, drawnPoint.x, drawnPoint.y),
    ).toEqual({ playerNumber: 3, field: setPieceMode.key });
    expect(
      hitTestPitchMarker(m, setPieceTeam, setPieceMode, 99, far.x, far.y),
    ).toBeNull();
  });
});

describe('drawTacticalPitch all modes and graphics', () => {
  const m = metrics();

  const modeCases = PITCH_MODES.map(
    (mode) => [mode.id, mode] as [string, PitchMode],
  );

  it.each(modeCases)(
    'draws the expected marker count and ball landmark for %s',
    (_id, mode) => {
      const team =
        mode.kind === 'set_piece' && mode.requiresOnBall
          ? makeTeam(mode.key)
          : makeTeam();
      const { ctx, calls } = createMockContext();

      drawTacticalPitch(ctx, m, {
        team,
        mode,
        selectedPlayerNumber: 1,
        errorPlayerNumbers: new Set(),
        hoverCell: null,
      });

      const labels = boldLabels(calls).map((label) => label.text);
      if (mode.kind === 'pair') {
        expect(labels).toHaveLength(22);
      } else {
        expect(labels).toHaveLength(mode.requiresOnBall ? 10 : 11);
        const landmark = cellToPx(m, mode.ballLandmark.c, mode.ballLandmark.r);
        expect(
          calls.some(
            (call) =>
              call.op === 'arc' &&
              Math.abs(call.args[0] - landmark.x) < 0.01 &&
              Math.abs(call.args[1] - landmark.y) < 0.01 &&
              call.fillStyle === '#ffffff',
          ),
        ).toBe(true);
      }
      expect(labels[labels.length - 1]).toBe('1');
    },
  );

  it('draws A..Z column labels, 1..40 row labels, and regulation pitch markings', () => {
    const mode = modeById('play_attack');
    const team = makeTeam();
    const { ctx, calls } = createMockContext();

    drawTacticalPitch(ctx, m, {
      team,
      mode,
      selectedPlayerNumber: 1,
      errorPlayerNumbers: new Set(),
      hoverCell: null,
    });

    const axisLabels = calls
      .filter((call) => call.op === 'fillText' && call.font.startsWith('400 '))
      .map((call) => call.text);
    for (const letter of 'ABCDEFGHIJKLMNOPQRSTUVWXYZ') {
      expect(
        axisLabels.filter((label) => label === letter).length,
      ).toBeGreaterThanOrEqual(2);
    }
    for (let row = 1; row <= 40; row += 1) {
      expect(axisLabels).toContain(String(row));
    }

    const hasRect = (x: number, y: number, w: number, h: number) =>
      calls.some(
        (call) =>
          call.op === 'strokeRect' &&
          Math.abs(call.args[0] - x) < 0.01 &&
          Math.abs(call.args[1] - y) < 0.01 &&
          Math.abs(call.args[2] - w) < 0.01 &&
          Math.abs(call.args[3] - h) < 0.01,
      );
    const fieldW = m.cell * 26;
    const fieldH = m.cell * 40;
    const midX = m.padL + fieldW / 2;
    const midY = m.padT + fieldH / 2;
    const penaltyW = m.cell * 14;
    const penaltyH = m.cell * 6;
    const goalW = m.cell * 4;

    expect(hasRect(m.padL, m.padT, fieldW, fieldH)).toBe(true);
    expect(hasRect(midX - penaltyW / 2, m.padT, penaltyW, penaltyH)).toBe(true);
    expect(
      hasRect(midX - penaltyW / 2, m.padT + fieldH - penaltyH, penaltyW, penaltyH),
    ).toBe(true);
    expect(hasRect(midX - goalW / 2, m.padT - 4, goalW, 4)).toBe(true);
    expect(hasRect(midX - goalW / 2, m.padT + fieldH, goalW, 4)).toBe(true);
    expect(
      calls.some(
        (call) =>
          call.op === 'arc' &&
          Math.abs(call.args[0] - midX) < 0.01 &&
          Math.abs(call.args[1] - midY) < 0.01 &&
          Math.abs(call.args[2] - m.cell * 3.5) < 0.01,
      ),
    ).toBe(true);
  });

  it.each(['play_attack', 'play_defence'] as const)(
    'draws displacement arrows and the selected halo for %s',
    (modeId) => {
      const mode = modeById(modeId);
      if (mode.kind !== 'pair') {
        throw new Error('Expected pair mode');
      }
      const team = makeTeam();
      const { ctx, calls } = createMockContext();

      drawTacticalPitch(ctx, m, {
        team,
        mode,
        selectedPlayerNumber: 1,
        errorPlayerNumbers: new Set(),
        hoverCell: null,
      });

      const playerOne = team.players[0];
      const baseCell = parseGridCell(playerOne.play_positions[mode.baseKey])!;
      const shiftCell = parseGridCell(playerOne.play_positions[mode.shiftKey])!;
      const basePoint = cellToPx(m, baseCell.c, baseCell.r);
      const shiftPoint = cellToPx(m, shiftCell.c, shiftCell.r);
      const near = (actual: number, expected: number) =>
        Math.abs(actual - expected) < 0.01;

      expect(
        calls.some(
          (call) =>
            call.op === 'moveTo' &&
            near(call.args[0], basePoint.x) &&
            near(call.args[1], basePoint.y),
        ),
      ).toBe(true);
      expect(
        calls.some(
          (call) =>
            call.op === 'lineTo' &&
            near(call.args[0], shiftPoint.x) &&
            near(call.args[1], shiftPoint.y),
        ),
      ).toBe(true);
      const haloColor =
        mode.tone === 'attack'
          ? 'rgba(16, 185, 129, 0.22)'
          : 'rgba(56, 189, 248, 0.22)';
      expect(
        calls.some(
          (call) => call.op === 'fillRect' && call.fillStyle === haloColor,
        ),
      ).toBe(true);
    },
  );

  const errorCases: Array<[string, PitchMode, ReadonlySet<number>, number]> = [
    ['kick_off_own', modeById('kick_off_own'), new Set([3, 10]), 1],
    ['corner_opp_right', modeById('corner_opp_right'), new Set([3, 10]), 2],
  ];

  it.each(errorCases)(
    'draws compiler-error dots only on drawn set-piece markers for %s',
    (_id, mode, errorPlayerNumbers, expectedDots) => {
      const team =
        mode.kind === 'set_piece' && mode.requiresOnBall
          ? makeTeam(mode.key)
          : makeTeam();
      const { ctx, calls } = createMockContext();

      drawTacticalPitch(ctx, m, {
        team,
        mode,
        selectedPlayerNumber: 1,
        errorPlayerNumbers,
        hoverCell: null,
      });

      const errorDots = calls.filter(
        (call) => call.op === 'fillRect' && call.fillStyle === '#f87171',
      );
      expect(errorDots).toHaveLength(expectedDots);
    },
  );
});
