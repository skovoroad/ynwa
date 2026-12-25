import type { MatchReplay, ReplayZone, ReplayZoneGeometry } from '../api/types';
import type { PitchSize } from './layout';
import type { PlayerFacing, SampledFrame } from './replay';
import { resolvePlayerReaction, type ReactionScene } from './reactions';
import {
  ballRadius,
  drawBallSprite,
  drawPlayerPose,
  drawRunnerSprite,
  playerKitColor,
  runnerPixelSize,
} from './sprites';

export const BALL_OWNER_OFFSET = { x: 8, y: 6 };
export const GOAL_NET_FILL = 'rgba(255, 255, 255, 0.08)';
export const GOAL_FRAME_COLOR = '#ffffff';
const GOAL_NET_LINE_COLOR = 'rgba(255, 255, 255, 0.28)';
export const BALL_OWNER_VERTICAL_OFFSET = 4;
export const GRID_COLUMNS = 40;
export const GRID_ROWS = 26;

const DEFAULT_WIDTH_CM = 6800;
const DEFAULT_LENGTH_CM = 10500;

const BACKGROUND_COLOR = '#08131f';
const TURF_COLORS = ['#1b4332', '#1f5138'];
const LINE_COLOR = 'rgba(255, 255, 255, 0.75)';
const GRID_COLOR = 'rgba(255, 255, 255, 0.12)';
const LABEL_COLOR = 'rgba(255, 255, 255, 0.55)';

export interface RenderSceneOptions {
  replay: MatchReplay | null;
  frame: SampledFrame | null;
  size: PitchSize;
  playTimeMs?: number;
  reaction?: ReactionScene | null;
  dpr?: number;
}

interface Projection {
  x: (z_cm: number) => number;
  y: (x_cm: number) => number;
  scaleZ: number;
  scaleX: number;
  lengthCm: number;
}

function createProjection(
  widthCm: number,
  lengthCm: number,
  size: PitchSize,
): Projection {
  const scaleZ = lengthCm > 0 ? size.pitchW / lengthCm : 0;
  const scaleX = widthCm > 0 ? size.pitchH / widthCm : 0;
  return {
    x: (z_cm) => size.padX + z_cm * scaleZ,
    y: (x_cm) => size.padY + x_cm * scaleX,
    scaleZ,
    scaleX,
    lengthCm,
  };
}

function fallbackZones(): ReplayZone[] {
  return [
    {
      name: 'field',
      team_index: null,
      geometry: {
        kind: 'rectangle',
        min_x_cm: 0,
        min_z_cm: 0,
        max_x_cm: DEFAULT_WIDTH_CM,
        max_z_cm: DEFAULT_LENGTH_CM,
      },
    },
    {
      name: 'center_circle',
      team_index: null,
      geometry: {
        kind: 'circle',
        center_x_cm: DEFAULT_WIDTH_CM / 2,
        center_z_cm: DEFAULT_LENGTH_CM / 2,
        radius_cm: 915,
      },
    },
    {
      name: 'center_spot',
      team_index: null,
      geometry: {
        kind: 'point',
        x_cm: DEFAULT_WIDTH_CM / 2,
        z_cm: DEFAULT_LENGTH_CM / 2,
      },
    },
  ];
}

function drawTurf(ctx: CanvasRenderingContext2D, size: PitchSize): void {
  ctx.fillStyle = BACKGROUND_COLOR;
  ctx.fillRect(0, 0, size.width, size.height);
  const stripeCount = 10;
  const stripeWidth = size.pitchW / stripeCount;
  for (let index = 0; index < stripeCount; index += 1) {
    ctx.fillStyle = TURF_COLORS[index % TURF_COLORS.length];
    ctx.fillRect(
      size.padX + index * stripeWidth,
      size.padY,
      stripeWidth,
      size.pitchH,
    );
  }
}

function drawRectangleZone(
  ctx: CanvasRenderingContext2D,
  zone: ReplayZone,
  geometry: Extract<ReplayZoneGeometry, { kind: 'rectangle' }>,
  projection: Projection,
): void {
  const left = projection.x(geometry.min_z_cm);
  const right = projection.x(geometry.max_z_cm);
  const top = projection.y(geometry.min_x_cm);
  const bottom = projection.y(geometry.max_x_cm);
  const width = right - left;
  const height = bottom - top;

  if (zone.name === 'goal') {
    ctx.fillStyle = GOAL_NET_FILL;
    ctx.fillRect(left, top, width, height);
    ctx.strokeStyle = GOAL_NET_LINE_COLOR;
    ctx.lineWidth = 1;
    const netColumns = 4;
    const netRows = 4;
    ctx.beginPath();
    for (let column = 1; column < netColumns; column += 1) {
      const x = left + (width * column) / netColumns;
      ctx.moveTo(x, top);
      ctx.lineTo(x, bottom);
    }
    for (let row = 1; row < netRows; row += 1) {
      const y = top + (height * row) / netRows;
      ctx.moveTo(left, y);
      ctx.lineTo(right, y);
    }
    ctx.stroke();

    ctx.strokeStyle = GOAL_FRAME_COLOR;
    ctx.lineWidth = 2;
    ctx.strokeRect(left, top, width, height);

    // Emphasize the far, field-opposite edge of the net.
    const goalCenterZ = (geometry.min_z_cm + geometry.max_z_cm) / 2;
    const farX = goalCenterZ < projection.lengthCm / 2 ? left : right;
    ctx.beginPath();
    ctx.moveTo(farX, top);
    ctx.lineTo(farX, bottom);
    ctx.lineWidth = 3;
    ctx.stroke();
    return;
  }

  ctx.strokeStyle = LINE_COLOR;
  ctx.lineWidth = 1.5;
  ctx.strokeRect(left, top, width, height);
}

function drawCircleZone(
  ctx: CanvasRenderingContext2D,
  geometry: Extract<ReplayZoneGeometry, { kind: 'circle' }>,
  projection: Projection,
): void {
  const centerX = projection.x(geometry.center_z_cm);
  const centerY = projection.y(geometry.center_x_cm);
  const radius = geometry.radius_cm * projection.scaleZ;
  ctx.strokeStyle = LINE_COLOR;
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.arc(centerX, centerY, radius, 0, Math.PI * 2);
  ctx.stroke();
}

function drawArcZone(
  ctx: CanvasRenderingContext2D,
  geometry: Extract<ReplayZoneGeometry, { kind: 'arc' }>,
  projection: Projection,
): void {
  const centerX = projection.x(geometry.center_z_cm);
  const centerY = projection.y(geometry.center_x_cm);
  const radiusX = geometry.radius_cm * projection.scaleZ;
  const radiusY = geometry.radius_cm * projection.scaleX;
  const startCanvas = Math.PI / 2 - geometry.start_angle_rad;
  const endCanvas = Math.PI / 2 - geometry.end_angle_rad;
  ctx.strokeStyle = LINE_COLOR;
  ctx.lineWidth = 1.5;
  ctx.beginPath();
  ctx.ellipse(
    centerX,
    centerY,
    radiusX,
    radiusY,
    0,
    startCanvas,
    endCanvas,
    true,
  );
  ctx.stroke();
}

function drawPointZone(
  ctx: CanvasRenderingContext2D,
  geometry: Extract<ReplayZoneGeometry, { kind: 'point' }>,
  projection: Projection,
): void {
  const x = projection.x(geometry.z_cm);
  const y = projection.y(geometry.x_cm);
  ctx.fillStyle = LINE_COLOR;
  ctx.fillRect(x - 1.5, y - 1.5, 3, 3);
}

function drawZones(
  ctx: CanvasRenderingContext2D,
  zones: ReplayZone[],
  projection: Projection,
): void {
  for (const zone of zones) {
    const geometry = zone.geometry;
    switch (geometry.kind) {
      case 'rectangle':
        drawRectangleZone(ctx, zone, geometry, projection);
        break;
      case 'circle':
        drawCircleZone(ctx, geometry, projection);
        break;
      case 'arc':
        drawArcZone(ctx, geometry, projection);
        break;
      case 'point':
        drawPointZone(ctx, geometry, projection);
        break;
    }
  }
}

function drawGrid(
  ctx: CanvasRenderingContext2D,
  size: PitchSize,
): void {
  ctx.strokeStyle = GRID_COLOR;
  ctx.lineWidth = 1;
  // Performance: one path and one stroke for the whole grid instead of 68 draws.
  ctx.beginPath();
  for (let column = 0; column <= GRID_COLUMNS; column += 1) {
    const x = size.padX + (size.pitchW * column) / GRID_COLUMNS;
    ctx.moveTo(x, size.padY);
    ctx.lineTo(x, size.padY + size.pitchH);
  }
  for (let row = 0; row <= GRID_ROWS; row += 1) {
    const y = size.padY + (size.pitchH * row) / GRID_ROWS;
    ctx.moveTo(size.padX, y);
    ctx.lineTo(size.padX + size.pitchW, y);
  }
  ctx.stroke();
}

function drawLabels(ctx: CanvasRenderingContext2D, size: PitchSize): void {
  ctx.fillStyle = LABEL_COLOR;
  ctx.font = `${Math.max(8, Math.min(11, size.padY))}px monospace`;
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';

  const topLabelY = size.padY / 2;
  const bottomLabelY = size.padY + size.pitchH + size.padY / 2;
  const leftLabelX = size.padX / 2;
  const rightLabelX = size.padX + size.pitchW + size.padX / 2;

  for (let column = 1; column <= GRID_COLUMNS; column += 1) {
    const x =
      size.padX + (size.pitchW * (column - 0.5)) / GRID_COLUMNS;
    ctx.fillText(String(column), x, topLabelY);
    ctx.fillText(String(column), x, bottomLabelY);
  }

  for (let row = 0; row < GRID_ROWS; row += 1) {
    const y = size.padY + (size.pitchH * (row + 0.5)) / GRID_ROWS;
    const letter = String.fromCharCode(65 + row);
    ctx.fillText(letter, leftLabelX, y);
    ctx.fillText(letter, rightLabelX, y);
  }
}

let cachedMonoFont: string | null = null;

function monoFont(): string {
  if (cachedMonoFont !== null) {
    return cachedMonoFont;
  }
  // Performance: getComputedStyle forces synchronous style recalculation, so
  // resolve the font once per session rather than on every animation frame.
  let value = '';
  if (
    typeof document !== 'undefined' &&
    typeof getComputedStyle === 'function'
  ) {
    value = getComputedStyle(document.body)
      .getPropertyValue('--font-mono')
      .trim();
  }
  cachedMonoFont = value || 'monospace';
  return cachedMonoFont;
}

function ballOwnerOffset(facing: PlayerFacing): { x: number; y: number } {
  switch (facing) {
    case 'right':
      return { x: BALL_OWNER_OFFSET.x, y: BALL_OWNER_OFFSET.y };
    case 'left':
      return { x: -BALL_OWNER_OFFSET.x, y: BALL_OWNER_OFFSET.y };
    case 'front':
      return {
        x: 0,
        y: BALL_OWNER_OFFSET.y + BALL_OWNER_VERTICAL_OFFSET,
      };
    case 'back':
      return {
        x: 0,
        y: BALL_OWNER_OFFSET.y - BALL_OWNER_VERTICAL_OFFSET,
      };
  }
}

function drawEntities(
  ctx: CanvasRenderingContext2D,
  replay: MatchReplay,
  frame: SampledFrame,
  size: PitchSize,
  projection: Projection,
  playTimeMs: number,
  reaction: ReactionScene | null,
): void {
  const cellSize = Math.min(
    size.pitchW / GRID_COLUMNS,
    size.pitchH / GRID_ROWS,
  );
  const px = runnerPixelSize(cellSize);
  const bR = ballRadius(cellSize);
  const timeSeconds = reaction !== null ? 0 : playTimeMs / 1000;
  const font = monoFont();

  replay.header.players.forEach((player, index) => {
    const sampled = frame.players[index];
    if (!sampled) {
      return;
    }
    const phaseOffset =
      player.team_index === 0
        ? player.number % 2
        : (player.number + 1) % 2;
    const x = projection.x(sampled.z_cm);
    const y = projection.y(sampled.x_cm);
    const spriteOptions = {
      shirtColor: playerKitColor(player.team_index, player.number),
      number: player.number,
      phaseOffset,
      facing: sampled.facing,
      px,
      stride: sampled.stride,
      monoFont: font,
    };
    const reactionPose = reaction
      ? resolvePlayerReaction(reaction, player.team_index)
      : null;
    if (reactionPose) {
      drawPlayerPose(ctx, x, y, {
        ...spriteOptions,
        pose: reactionPose.pose,
        progress: reactionPose.progress,
      });
    } else {
      drawRunnerSprite(ctx, x, y, spriteOptions);
    }
  });

  const owner =
    frame.ball_owner !== null ? frame.players[frame.ball_owner] : undefined;
  if (owner) {
    const offset = ballOwnerOffset(owner.facing);
    drawBallSprite(
      ctx,
      projection.x(owner.z_cm) + offset.x,
      projection.y(owner.x_cm) + offset.y,
      bR,
      timeSeconds,
    );
    return;
  }

  drawBallSprite(
    ctx,
    projection.x(frame.ball.z_cm),
    projection.y(frame.ball.x_cm),
    bR,
    timeSeconds,
  );
}

interface StaticPitchKey {
  width: number;
  height: number;
  padX: number;
  padY: number;
  pitchW: number;
  pitchH: number;
  dpr: number;
  widthCm: number;
  lengthCm: number;
  zones: ReplayZone[] | null;
}

interface StaticPitchCache {
  canvas: HTMLCanvasElement;
  ctx: CanvasRenderingContext2D;
  key: StaticPitchKey;
}

let staticPitchCache: StaticPitchCache | null = null;
let offscreenUnavailable = false;

// Test-only hook to isolate module-level caches between test cases.
export function resetRendererCache(): void {
  cachedMonoFont = null;
  staticPitchCache = null;
  offscreenUnavailable = false;
}

function sameStaticPitchKey(a: StaticPitchKey, b: StaticPitchKey): boolean {
  return (
    a.width === b.width &&
    a.height === b.height &&
    a.padX === b.padX &&
    a.padY === b.padY &&
    a.pitchW === b.pitchW &&
    a.pitchH === b.pitchH &&
    a.dpr === b.dpr &&
    a.widthCm === b.widthCm &&
    a.lengthCm === b.lengthCm &&
    a.zones === b.zones
  );
}

function drawStaticPitch(
  ctx: CanvasRenderingContext2D,
  zones: ReplayZone[],
  size: PitchSize,
  projection: Projection,
): void {
  drawTurf(ctx, size);
  drawZones(ctx, zones, projection);
  drawGrid(ctx, size);
  drawLabels(ctx, size);
}

function rebuildStaticPitchCache(
  key: StaticPitchKey,
  zones: ReplayZone[],
  size: PitchSize,
  projection: Projection,
): StaticPitchCache | null {
  if (offscreenUnavailable || typeof document === 'undefined') {
    return null;
  }
  const canvas = staticPitchCache?.canvas ?? document.createElement('canvas');
  const offCtx =
    staticPitchCache?.ctx ??
    (canvas.getContext('2d') as CanvasRenderingContext2D | null);
  if (!offCtx) {
    offscreenUnavailable = true;
    return null;
  }

  const pixelWidth = Math.max(1, Math.round(size.width * key.dpr));
  const pixelHeight = Math.max(1, Math.round(size.height * key.dpr));
  if (canvas.width !== pixelWidth) {
    canvas.width = pixelWidth;
  }
  if (canvas.height !== pixelHeight) {
    canvas.height = pixelHeight;
  }
  offCtx.setTransform(key.dpr, 0, 0, key.dpr, 0, 0);
  drawStaticPitch(offCtx, zones, size, projection);

  const cache: StaticPitchCache = { canvas, ctx: offCtx, key };
  staticPitchCache = cache;
  return cache;
}

export function renderMatch(
  ctx: CanvasRenderingContext2D,
  options: RenderSceneOptions,
): void {
  const {
    replay,
    frame,
    size,
    playTimeMs = 0,
    reaction = null,
    dpr = 1,
  } = options;
  if (size.width <= 0 || size.height <= 0) {
    return;
  }

  const widthCm = replay?.header.width_cm ?? DEFAULT_WIDTH_CM;
  const lengthCm = replay?.header.length_cm ?? DEFAULT_LENGTH_CM;
  const zones = replay?.header.zones ?? null;
  const projection = createProjection(widthCm, lengthCm, size);
  const key: StaticPitchKey = {
    width: size.width,
    height: size.height,
    padX: size.padX,
    padY: size.padY,
    pitchW: size.pitchW,
    pitchH: size.pitchH,
    dpr,
    widthCm,
    lengthCm,
    zones,
  };

  // Performance: the pitch background is static between resizes/replays, so
  // redraw it offscreen once and blit it with a single drawImage per frame.
  const cache =
    staticPitchCache && sameStaticPitchKey(staticPitchCache.key, key)
      ? staticPitchCache
      : rebuildStaticPitchCache(
          key,
          zones ?? fallbackZones(),
          size,
          projection,
        );

  if (cache) {
    ctx.drawImage(cache.canvas, 0, 0, size.width, size.height);
  } else {
    drawStaticPitch(ctx, zones ?? fallbackZones(), size, projection);
  }

  if (replay && frame) {
    drawEntities(ctx, replay, frame, size, projection, playTimeMs, reaction);
  }
}
