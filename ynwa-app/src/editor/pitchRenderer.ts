import type { TeamDetails, TeamPlayer } from '../api/types';
import {
  GRID_COLUMNS,
  GRID_ROWS,
  parseGridCell,
  type GridCell,
  type PitchMode,
  type PitchTone,
} from './pitchModel';

export const PITCH_PAD_LEFT = 26;
export const PITCH_PAD_RIGHT = 12;
export const PITCH_PAD_TOP = 20;
export const PITCH_PAD_BOTTOM = 20;

const BACKGROUND_COLOR = '#0a0e13';
const TURF_COLOR = '#0c1714';
const GRID_COLOR = 'rgba(16, 185, 129, 0.09)';
const PITCH_LINE_COLOR = 'rgba(16, 185, 129, 0.42)';
const GOAL_LINE_COLOR = 'rgba(16, 185, 129, 0.7)';
const LABEL_COLOR = 'rgba(138, 160, 181, 0.55)';
const LABEL_HOVER_COLOR = '#34d399';
const HOVER_COLUMN_COLOR = 'rgba(16, 185, 129, 0.08)';
const HOVER_CELL_COLOR = 'rgba(16, 185, 129, 0.22)';
const ERROR_COLOR = '#f87171';
const BALL_COLOR = '#ffffff';

export interface PitchMetrics {
  padL: number;
  padR: number;
  padT: number;
  padB: number;
  cell: number;
  width: number;
  height: number;
  dpr: number;
}

export interface HitTestResult {
  playerNumber: number;
  field: string;
}

export interface DrawTacticalPitchParams {
  team: TeamDetails;
  mode: PitchMode;
  selectedPlayerNumber: number;
  errorPlayerNumbers: ReadonlySet<number>;
  hoverCell: GridCell | null;
}

export function computePitchMetrics(
  availW: number,
  availH: number,
  dpr = 1,
): PitchMetrics | null {
  if (availW <= 0 || availH <= 0) {
    return null;
  }
  const usableW = availW - PITCH_PAD_LEFT - PITCH_PAD_RIGHT;
  const usableH = availH - PITCH_PAD_TOP - PITCH_PAD_BOTTOM;
  if (usableW < 1 || usableH < 1) {
    return null;
  }
  const cell = Math.max(
    1,
    Math.floor(Math.min(usableW / GRID_COLUMNS, usableH / GRID_ROWS)),
  );
  return {
    padL: PITCH_PAD_LEFT,
    padR: PITCH_PAD_RIGHT,
    padT: PITCH_PAD_TOP,
    padB: PITCH_PAD_BOTTOM,
    cell,
    width: PITCH_PAD_LEFT + cell * GRID_COLUMNS + PITCH_PAD_RIGHT,
    height: PITCH_PAD_TOP + cell * GRID_ROWS + PITCH_PAD_BOTTOM,
    dpr: dpr > 0 ? dpr : 1,
  };
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

export function cellToPx(
  metrics: PitchMetrics,
  c: number,
  r: number,
): { x: number; y: number } {
  return {
    x: metrics.padL + (c - 0.5) * metrics.cell,
    y: metrics.padT + (GRID_ROWS - r + 0.5) * metrics.cell,
  };
}

export function pxToCell(metrics: PitchMetrics, x: number, y: number): GridCell {
  return {
    c: clamp(Math.floor((x - metrics.padL) / metrics.cell) + 1, 1, GRID_COLUMNS),
    r: clamp(
      GRID_ROWS - Math.floor((y - metrics.padT) / metrics.cell),
      1,
      GRID_ROWS,
    ),
  };
}

function hitRadius(metrics: PitchMetrics): number {
  return Math.max(12, metrics.cell * 0.95);
}

function hitPoint(
  metrics: PitchMetrics,
  point: { x: number; y: number },
  mx: number,
  my: number,
): boolean {
  return Math.hypot(mx - point.x, my - point.y) <= hitRadius(metrics);
}

function orderedPlayers(
  team: TeamDetails,
  selectedPlayerNumber: number,
): TeamPlayer[] {
  return [
    ...team.players.filter((player) => player.number !== selectedPlayerNumber),
    ...team.players.filter((player) => player.number === selectedPlayerNumber),
  ];
}

function hitOrderedPlayers(
  team: TeamDetails,
  selectedPlayerNumber: number,
): TeamPlayer[] {
  return [
    ...team.players.filter((player) => player.number === selectedPlayerNumber),
    ...team.players.filter((player) => player.number !== selectedPlayerNumber),
  ];
}

export function hitTestPitchMarker(
  metrics: PitchMetrics,
  team: TeamDetails,
  mode: PitchMode,
  selectedPlayerNumber: number,
  mx: number,
  my: number,
): HitTestResult | null {
  const players = hitOrderedPlayers(team, selectedPlayerNumber);

  if (mode.kind === 'pair') {
    for (const player of players) {
      const cell = parseGridCell(player.play_positions[mode.baseKey] ?? '');
      if (!cell) {
        continue;
      }
      const point = cellToPx(metrics, cell.c, cell.r);
      if (hitPoint(metrics, point, mx, my)) {
        return { playerNumber: player.number, field: mode.baseKey };
      }
    }
    for (const player of players) {
      const cell = parseGridCell(player.play_positions[mode.shiftKey] ?? '');
      if (!cell) {
        continue;
      }
      const point = cellToPx(metrics, cell.c, cell.r);
      if (hitPoint(metrics, point, mx, my)) {
        return { playerNumber: player.number, field: mode.shiftKey };
      }
    }
    return null;
  }

  for (const player of players) {
    const raw = player.set_piece_positions[mode.key] ?? '';
    if (raw === 'on_ball') {
      continue;
    }
    const cell = parseGridCell(raw);
    if (!cell) {
      continue;
    }
    const point = cellToPx(metrics, cell.c, cell.r);
    if (hitPoint(metrics, point, mx, my)) {
      return { playerNumber: player.number, field: mode.key };
    }
  }
  return null;
}

function monoFont(): string {
  if (
    typeof document !== 'undefined' &&
    typeof getComputedStyle === 'function'
  ) {
    const value = getComputedStyle(document.body)
      .getPropertyValue('--font-mono')
      .trim();
    if (value) {
      return value;
    }
  }
  return 'monospace';
}

function drawGridAndMarkings(
  ctx: CanvasRenderingContext2D,
  metrics: PitchMetrics,
  hoverCell: GridCell | null,
): void {
  const { padL, padT, cell } = metrics;
  const fieldW = cell * GRID_COLUMNS;
  const fieldH = cell * GRID_ROWS;
  const monospace = monoFont();

  ctx.fillStyle = BACKGROUND_COLOR;
  ctx.fillRect(0, 0, metrics.width, metrics.height);
  ctx.fillStyle = TURF_COLOR;
  ctx.fillRect(padL, padT, fieldW, fieldH);

  if (hoverCell) {
    const hx = padL + (hoverCell.c - 1) * cell;
    const hy = padT + (GRID_ROWS - hoverCell.r) * cell;
    ctx.fillStyle = HOVER_COLUMN_COLOR;
    ctx.fillRect(hx, padT, cell, fieldH);
    ctx.fillRect(padL, hy, fieldW, cell);
    ctx.fillStyle = HOVER_CELL_COLOR;
    ctx.fillRect(hx, hy, cell, cell);
  }

  ctx.strokeStyle = GRID_COLOR;
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (let column = 0; column <= GRID_COLUMNS; column += 1) {
    const x = padL + column * cell + 0.5;
    ctx.moveTo(x, padT);
    ctx.lineTo(x, padT + fieldH);
  }
  for (let row = 0; row <= GRID_ROWS; row += 1) {
    const y = padT + row * cell + 0.5;
    ctx.moveTo(padL, y);
    ctx.lineTo(padL + fieldW, y);
  }
  ctx.stroke();

  const labelSize = Math.max(7, Math.min(10, Math.floor(cell * 0.72)));
  ctx.font = `400 ${labelSize}px ${monospace}`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (let column = 1; column <= GRID_COLUMNS; column += 1) {
    const hovered = hoverCell?.c === column;
    ctx.fillStyle = hovered ? LABEL_HOVER_COLOR : LABEL_COLOR;
    const x = padL + (column - 0.5) * cell;
    const letter = String.fromCharCode(64 + column);
    ctx.fillText(letter, x, padT * 0.5);
    ctx.fillText(letter, x, padT + fieldH + (metrics.height - padT - fieldH) * 0.55);
  }
  ctx.textAlign = 'right';
  for (let row = 1; row <= GRID_ROWS; row += 1) {
    const hovered = hoverCell?.r === row;
    ctx.fillStyle = hovered ? LABEL_HOVER_COLOR : LABEL_COLOR;
    const y = padT + (GRID_ROWS - row + 0.5) * cell;
    ctx.fillText(String(row), padL - 5, y + 0.5);
  }

  ctx.strokeStyle = PITCH_LINE_COLOR;
  ctx.lineWidth = 1.5;
  ctx.strokeRect(padL, padT, fieldW, fieldH);

  const midX = padL + fieldW / 2;
  const midY = padT + fieldH / 2;
  ctx.beginPath();
  ctx.moveTo(padL, midY);
  ctx.lineTo(padL + fieldW, midY);
  ctx.stroke();
  ctx.beginPath();
  ctx.arc(midX, midY, cell * 3.5, 0, Math.PI * 2);
  ctx.stroke();

  const penaltyW = cell * 14;
  const penaltyH = cell * 6;
  ctx.strokeRect(midX - penaltyW / 2, padT, penaltyW, penaltyH);
  ctx.strokeRect(midX - penaltyW / 2, padT + fieldH - penaltyH, penaltyW, penaltyH);

  ctx.strokeStyle = GOAL_LINE_COLOR;
  const goalW = cell * 4;
  ctx.strokeRect(midX - goalW / 2, padT - 4, goalW, 4);
  ctx.strokeRect(midX - goalW / 2, padT + fieldH, goalW, 4);
}

function drawBallLandmark(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
): void {
  ctx.save();
  ctx.fillStyle = BALL_COLOR;
  ctx.strokeStyle = BACKGROUND_COLOR;
  ctx.beginPath();
  ctx.arc(x, y, radius, 0, Math.PI * 2);
  ctx.fill();
  ctx.lineWidth = 1.5;
  ctx.stroke();
  ctx.restore();
}

function markerRadius(metrics: PitchMetrics): number {
  return Math.max(8, metrics.cell * 0.72);
}

function ghostRadius(metrics: PitchMetrics): number {
  return Math.max(6, metrics.cell * 0.54);
}

function selectedHaloColor(tone: PitchTone): string {
  return tone === 'attack'
    ? 'rgba(16, 185, 129, 0.22)'
    : 'rgba(56, 189, 248, 0.22)';
}

function drawMarker(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
  label: string,
  fill: string,
  stroke: string,
  textColor: string,
  fontSize: number,
): void {
  ctx.save();
  ctx.fillStyle = fill;
  ctx.fillRect(x - radius, y - radius, radius * 2, radius * 2);
  ctx.strokeStyle = stroke;
  ctx.lineWidth = 1.5;
  ctx.strokeRect(x - radius, y - radius, radius * 2, radius * 2);
  ctx.fillStyle = textColor;
  ctx.font = `700 ${fontSize}px ${monoFont()}`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  ctx.fillText(label, x, y + 0.5);
  ctx.restore();
}

function drawErrorDot(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  radius: number,
): void {
  ctx.save();
  ctx.fillStyle = ERROR_COLOR;
  ctx.fillRect(x + radius - 4, y - radius - 3, 7, 7);
  ctx.strokeStyle = BACKGROUND_COLOR;
  ctx.lineWidth = 1;
  ctx.strokeRect(x + radius - 4, y - radius - 3, 7, 7);
  ctx.restore();
}

function drawArrow(
  ctx: CanvasRenderingContext2D,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
  color: string,
  width: number,
): void {
  const dx = x2 - x1;
  const dy = y2 - y1;
  const length = Math.hypot(dx, dy);
  if (length < 4) {
    return;
  }
  const angle = Math.atan2(dy, dx);
  const head = Math.min(9, length * 0.35);
  ctx.save();
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineWidth = width;
  ctx.beginPath();
  ctx.moveTo(x1, y1);
  ctx.lineTo(x2, y2);
  ctx.stroke();
  ctx.beginPath();
  ctx.moveTo(x2, y2);
  ctx.lineTo(
    x2 - head * Math.cos(angle - 0.45),
    y2 - head * Math.sin(angle - 0.45),
  );
  ctx.lineTo(
    x2 - head * Math.cos(angle + 0.45),
    y2 - head * Math.sin(angle + 0.45),
  );
  ctx.closePath();
  ctx.fill();
  ctx.restore();
}

function drawPairMarkers(
  ctx: CanvasRenderingContext2D,
  metrics: PitchMetrics,
  players: TeamPlayer[],
  mode: Extract<PitchMode, { kind: 'pair' }>,
  selectedPlayerNumber: number,
  errorPlayerNumbers: ReadonlySet<number>,
): void {
  const isAttack = mode.tone === 'attack';
  const palette = isAttack
    ? {
        arrowSelected: 'rgba(56, 189, 248, 0.9)',
        arrowDim: 'rgba(56, 189, 248, 0.28)',
        ghostFillSelected: 'rgba(56, 189, 248, 0.34)',
        ghostFillDim: 'rgba(56, 189, 248, 0.14)',
        ghostStrokeSelected: 'rgba(56, 189, 248, 0.92)',
        ghostStrokeDim: 'rgba(56, 189, 248, 0.48)',
        ghostTextSelected: '#e0f2fe',
        ghostTextDim: 'rgba(186, 230, 253, 0.78)',
      }
    : {
        arrowSelected: 'rgba(245, 158, 11, 0.88)',
        arrowDim: 'rgba(245, 158, 11, 0.26)',
        ghostFillSelected: 'rgba(245, 158, 11, 0.30)',
        ghostFillDim: 'rgba(245, 158, 11, 0.12)',
        ghostStrokeSelected: 'rgba(245, 158, 11, 0.90)',
        ghostStrokeDim: 'rgba(245, 158, 11, 0.45)',
        ghostTextSelected: '#fef3c7',
        ghostTextDim: 'rgba(253, 230, 138, 0.74)',
      };
  const baseRadius = markerRadius(metrics);
  const ghostR = ghostRadius(metrics);

  for (const player of players) {
    const baseCell = parseGridCell(player.play_positions[mode.baseKey] ?? '');
    const shiftCell = parseGridCell(player.play_positions[mode.shiftKey] ?? '');
    if (!baseCell || !shiftCell) {
      continue;
    }
    const selected = player.number === selectedPlayerNumber;
    const basePoint = cellToPx(metrics, baseCell.c, baseCell.r);
    const shiftPoint = cellToPx(metrics, shiftCell.c, shiftCell.r);
    drawArrow(
      ctx,
      basePoint.x,
      basePoint.y,
      shiftPoint.x,
      shiftPoint.y,
      selected ? palette.arrowSelected : palette.arrowDim,
      selected ? 2.2 : 1.3,
    );
    drawMarker(
      ctx,
      shiftPoint.x,
      shiftPoint.y,
      ghostR,
      String(player.number),
      selected ? palette.ghostFillSelected : palette.ghostFillDim,
      selected ? palette.ghostStrokeSelected : palette.ghostStrokeDim,
      selected ? palette.ghostTextSelected : palette.ghostTextDim,
      9,
    );
  }

  for (const player of players) {
    const baseCell = parseGridCell(player.play_positions[mode.baseKey] ?? '');
    if (!baseCell) {
      continue;
    }
    const selected = player.number === selectedPlayerNumber;
    const hasError = errorPlayerNumbers.has(player.number);
    const point = cellToPx(metrics, baseCell.c, baseCell.r);
    const radius = selected ? baseRadius * 1.32 : baseRadius;
    if (selected) {
      const halo = radius + 4;
      ctx.fillStyle = selectedHaloColor(mode.tone);
      ctx.fillRect(point.x - halo, point.y - halo, halo * 2, halo * 2);
    }
    drawMarker(
      ctx,
      point.x,
      point.y,
      radius,
      String(player.number),
      selected
        ? isAttack
          ? '#10b981'
          : '#0284c7'
        : player.number === 1
          ? '#1e3a5f'
          : isAttack
            ? '#133128'
            : '#0f2744',
      hasError
        ? ERROR_COLOR
        : isAttack
          ? '#34d399'
          : '#38bdf8',
      selected ? (isAttack ? '#07140f' : '#e0f2fe') : '#e2eaf2',
      selected ? 12 : 10,
    );
    if (hasError) {
      drawErrorDot(ctx, point.x, point.y, radius);
    }
  }
}

function drawSetPieceMarkers(
  ctx: CanvasRenderingContext2D,
  metrics: PitchMetrics,
  players: TeamPlayer[],
  mode: Extract<PitchMode, { kind: 'set_piece' }>,
  selectedPlayerNumber: number,
  errorPlayerNumbers: ReadonlySet<number>,
): void {
  const isAttack = mode.tone === 'attack';
  const baseRadius = markerRadius(metrics);

  for (const player of players) {
    const raw = player.set_piece_positions[mode.key] ?? '';
    if (raw === 'on_ball') {
      continue;
    }
    const cell = parseGridCell(raw);
    if (!cell) {
      continue;
    }
    const selected = player.number === selectedPlayerNumber;
    const hasError = errorPlayerNumbers.has(player.number);
    const point = cellToPx(metrics, cell.c, cell.r);
    const radius = selected ? baseRadius * 1.3 : baseRadius;
    if (selected) {
      const halo = radius + 4;
      ctx.fillStyle = selectedHaloColor(mode.tone);
      ctx.fillRect(point.x - halo, point.y - halo, halo * 2, halo * 2);
    }
    drawMarker(
      ctx,
      point.x,
      point.y,
      radius,
      String(player.number),
      selected
        ? isAttack
          ? '#10b981'
          : '#0284c7'
        : isAttack
          ? '#133128'
          : '#0f2744',
      hasError ? ERROR_COLOR : isAttack ? '#34d399' : '#38bdf8',
      selected ? (isAttack ? '#07140f' : '#e0f2fe') : '#e2eaf2',
      selected ? 12 : 10,
    );
    if (hasError) {
      drawErrorDot(ctx, point.x, point.y, radius);
    }
  }
}

export function drawTacticalPitch(
  ctx: CanvasRenderingContext2D,
  metrics: PitchMetrics,
  params: DrawTacticalPitchParams,
): void {
  const {
    team,
    mode,
    selectedPlayerNumber,
    errorPlayerNumbers,
    hoverCell,
  } = params;
  if (metrics.cell < 1) {
    return;
  }

  drawGridAndMarkings(ctx, metrics, hoverCell);

  if (mode.kind === 'set_piece') {
    const landmark = cellToPx(
      metrics,
      mode.ballLandmark.c,
      mode.ballLandmark.r,
    );
    drawBallLandmark(
      ctx,
      landmark.x,
      landmark.y,
      Math.max(4, metrics.cell * 0.32),
    );
  }

  const players = orderedPlayers(team, selectedPlayerNumber);
  if (mode.kind === 'pair') {
    drawPairMarkers(
      ctx,
      metrics,
      players,
      mode,
      selectedPlayerNumber,
      errorPlayerNumbers,
    );
  } else {
    drawSetPieceMarkers(
      ctx,
      metrics,
      players,
      mode,
      selectedPlayerNumber,
      errorPlayerNumbers,
    );
  }
}
