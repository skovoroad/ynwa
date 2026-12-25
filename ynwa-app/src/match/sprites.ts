import type { PlayerFacing } from './replay';
import type { PlayerPose } from './reactions';

export const HOME_COLOR = '#ef4444';
export const AWAY_COLOR = '#38bdf8';
export const HOME_GOALKEEPER_COLOR = '#eab308';
export const AWAY_GOALKEEPER_COLOR = '#10b981';
export const BALL_COLOR = '#ffffff';

export interface RunnerSpriteOptions {
  shirtColor: string;
  number: number;
  phaseOffset: number;
  facing: PlayerFacing;
  px: number;
  stride: 0 | 1;
  monoFont: string;
}

export interface PoseSpriteOptions extends RunnerSpriteOptions {
  pose: PlayerPose;
  progress: number;
}

export function runnerPixelSize(cellSize: number): number {
  return Math.max(1.5, Math.round((cellSize / 8) * 2) / 2);
}

export function ballRadius(cellSize: number): number {
  return Math.max(3.5, Math.round(cellSize * 0.25));
}

export function playerKitColor(teamIndex: number, number: number): string {
  if (teamIndex === 1) {
    return number === 1 ? AWAY_GOALKEEPER_COLOR : AWAY_COLOR;
  }
  return number === 1 ? HOME_GOALKEEPER_COLOR : HOME_COLOR;
}

function drawNumberSuperscript(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  number: number,
  px: number,
  monoFont: string,
): void {
  const pFont = Math.max(8, Math.min(11, Math.round(px * 4.2)));
  const numX = Math.round(ix + px * 2.8);
  const numY = Math.round(iy - px * 4.8);
  ctx.font = `700 ${pFont}px ${monoFont}`;
  ctx.textAlign = 'left';
  ctx.textBaseline = 'middle';
  ctx.lineWidth = 2.2;
  ctx.lineJoin = 'round';
  ctx.strokeStyle = 'rgba(6, 16, 34, 0.9)';
  ctx.strokeText(String(number), numX, numY);
  ctx.fillStyle = 'rgba(248, 250, 252, 0.94)';
  ctx.fillText(String(number), numX, numY);
}

function drawRunnerShadow(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  px: number,
): void {
  const shW = Math.max(2, Math.round(px * 4.2));
  const shH = Math.max(1, Math.round(px * 1.2));
  const shY = Math.round(iy + px * 4.0);
  ctx.fillStyle = 'rgba(6, 16, 34, 0.28)';
  ctx.fillRect(Math.round(ix - shW * 0.5), shY, shW, shH);
  ctx.fillRect(
    Math.round(ix - shW * 0.35),
    shY - Math.max(1, Math.round(px * 0.35)),
    Math.round(shW * 0.7),
    Math.max(1, Math.round(px * 0.4)),
  );
}

function drawSideRunner(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  step: number,
  options: RunnerSpriteOptions,
): void {
  const { shirtColor, px } = options;
  const d = options.facing === 'left' ? -1 : 1;

  function pRect(lx: number, ly: number, lw: number, lh: number, color: string) {
    ctx.fillStyle = color;
    const rx = d === 1 ? ix + lx * px : ix - (lx + lw) * px;
    ctx.fillRect(
      Math.round(rx),
      Math.round(iy + ly * px),
      Math.round(lw * px),
      Math.round(lh * px),
    );
  }

  // Back leg
  if (step === 0) {
    pRect(-2.2, 2.1, 1.3, 2.0, '#d8a466');
    pRect(-2.4, 3.6, 1.6, 0.8, '#0f172a');
  } else {
    pRect(-0.6, 2.3, 1.3, 1.9, '#d8a466');
    pRect(-0.6, 3.7, 1.6, 0.8, '#0f172a');
  }

  // Torso & shorts
  pRect(-1.7, -2.0, 3.6, 3.5, '#061022');
  pRect(-1.3, -1.6, 2.8, 2.8, shirtColor);
  pRect(-1.5, 1.2, 3.0, 1.4, '#0f172a');

  // Front leg
  if (step === 0) {
    pRect(0.9, 2.2, 1.3, 1.9, '#f1c27d');
    pRect(1.0, 3.6, 1.8, 0.8, '#0f172a');
  } else {
    pRect(-1.6, 2.1, 1.3, 2.0, '#f1c27d');
    pRect(-1.4, 3.6, 1.7, 0.8, '#0f172a');
  }

  // Head
  pRect(-0.8, -4.8, 2.8, 2.8, '#061022');
  pRect(-0.4, -4.4, 2.0, 2.0, '#f1c27d');
  pRect(-0.6, -4.6, 1.8, 0.9, '#1e293b');
  pRect(-0.6, -3.9, 0.7, 1.1, '#1e293b');

  // Sleeve & forearm
  pRect(step === 0 ? 0.4 : -0.4, -1.0, 1.2, 1.2, shirtColor);
  pRect(step === 0 ? 1.1 : -0.7, -0.2, 1.0, 1.2, '#f1c27d');
}

function drawVerticalRunner(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  step: number,
  front: boolean,
  options: RunnerSpriteOptions,
): void {
  const { shirtColor, px } = options;

  function pRect(lx: number, ly: number, lw: number, lh: number, color: string) {
    ctx.fillStyle = color;
    ctx.fillRect(
      Math.round(ix + lx * px),
      Math.round(iy + ly * px),
      Math.round(lw * px),
      Math.round(lh * px),
    );
  }

  // Alternating legs, one planted lower and one lifted higher.
  if (step === 0) {
    pRect(-1.7, 2.1, 1.2, 1.8, '#d8a466');
    pRect(-1.8, 3.6, 1.4, 0.8, '#0f172a');
    pRect(0.5, 2.3, 1.2, 1.4, '#f1c27d');
    pRect(0.5, 3.4, 1.4, 0.8, '#0f172a');
  } else {
    pRect(-1.7, 2.3, 1.2, 1.4, '#d8a466');
    pRect(-1.8, 3.4, 1.4, 0.8, '#0f172a');
    pRect(0.5, 2.1, 1.2, 1.8, '#f1c27d');
    pRect(0.5, 3.6, 1.4, 0.8, '#0f172a');
  }

  // Torso & shorts
  pRect(-2.0, -2.0, 4.0, 3.5, '#061022');
  pRect(-1.6, -1.6, 3.2, 2.8, shirtColor);
  pRect(-1.8, 1.2, 3.6, 1.4, '#0f172a');

  // Arms on both sides with a small alternating swing.
  const armShift = step === 0 ? 0 : 0.3;
  pRect(-2.6, -1.0 - armShift, 1.0, 1.2, shirtColor);
  pRect(-2.6, -0.2 - armShift, 0.9, 1.2, '#f1c27d');
  pRect(1.6, -1.0 + armShift, 1.0, 1.2, shirtColor);
  pRect(1.7, -0.2 + armShift, 0.9, 1.2, '#f1c27d');

  // Head: face toward camera, full back of the head away from camera.
  pRect(-1.4, -4.8, 2.8, 2.8, '#061022');
  if (front) {
    pRect(-1.0, -4.4, 2.0, 2.0, '#f1c27d');
    pRect(-1.2, -4.6, 2.4, 0.9, '#1e293b');
    pRect(-1.2, -4.0, 0.4, 1.2, '#1e293b');
    pRect(0.8, -4.0, 0.4, 1.2, '#1e293b');
    pRect(-0.6, -3.6, 0.5, 0.5, '#061022');
    pRect(0.1, -3.6, 0.5, 0.5, '#061022');
  } else {
    pRect(-1.0, -4.4, 2.0, 2.0, '#1e293b');
    pRect(-0.6, -4.0, 1.2, 0.8, '#334155');
  }
}

export function drawRunnerSprite(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  options: RunnerSpriteOptions,
): void {
  const ix = Math.round(cx);
  const iy = Math.round(cy);
  const step = (options.stride + options.phaseOffset) % 2;

  drawRunnerShadow(ctx, ix, iy, options.px);
  if (options.facing === 'front' || options.facing === 'back') {
    drawVerticalRunner(
      ctx,
      ix,
      iy,
      step,
      options.facing === 'front',
      options,
    );
  } else {
    drawSideRunner(ctx, ix, iy, step, options);
  }
  drawNumberSuperscript(
    ctx,
    ix,
    iy,
    options.number,
    options.px,
    options.monoFont,
  );
}

function frontRect(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  px: number,
  lx: number,
  ly: number,
  lw: number,
  lh: number,
  color: string,
): void {
  ctx.fillStyle = color;
  ctx.fillRect(
    Math.round(ix + lx * px),
    Math.round(iy + ly * px),
    Math.round(lw * px),
    Math.round(lh * px),
  );
}

function drawFrontHead(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  px: number,
  headOffsetY: number,
): void {
  frontRect(ctx, ix, iy, px, -1.4, -4.8 + headOffsetY, 2.8, 2.8, '#061022');
  frontRect(ctx, ix, iy, px, -1.0, -4.4 + headOffsetY, 2.0, 2.0, '#f1c27d');
  frontRect(ctx, ix, iy, px, -1.2, -4.6 + headOffsetY, 2.4, 0.9, '#1e293b');
  frontRect(ctx, ix, iy, px, -1.2, -4.0 + headOffsetY, 0.4, 1.2, '#1e293b');
  frontRect(ctx, ix, iy, px, 0.8, -4.0 + headOffsetY, 0.4, 1.2, '#1e293b');
  frontRect(ctx, ix, iy, px, -0.6, -3.6 + headOffsetY, 0.5, 0.5, '#061022');
  frontRect(ctx, ix, iy, px, 0.1, -3.6 + headOffsetY, 0.5, 0.5, '#061022');
}

function drawStandingFront(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  options: RunnerSpriteOptions,
): void {
  const { px, shirtColor } = options;
  frontRect(ctx, ix, iy, px, -1.5, 2.1, 1.2, 1.8, '#d8a466');
  frontRect(ctx, ix, iy, px, -1.7, 3.6, 1.5, 0.8, '#0f172a');
  frontRect(ctx, ix, iy, px, 0.3, 2.1, 1.2, 1.8, '#f1c27d');
  frontRect(ctx, ix, iy, px, 0.2, 3.6, 1.5, 0.8, '#0f172a');
  frontRect(ctx, ix, iy, px, -2.0, -2.0, 4.0, 3.5, '#061022');
  frontRect(ctx, ix, iy, px, -1.6, -1.6, 3.2, 2.8, shirtColor);
  frontRect(ctx, ix, iy, px, -1.8, 1.2, 3.6, 1.4, '#0f172a');
  frontRect(ctx, ix, iy, px, -2.6, -1.0, 1.0, 1.2, shirtColor);
  frontRect(ctx, ix, iy, px, -2.6, -0.2, 0.9, 1.4, '#f1c27d');
  frontRect(ctx, ix, iy, px, 1.6, -1.0, 1.0, 1.2, shirtColor);
  frontRect(ctx, ix, iy, px, 1.7, -0.2, 0.9, 1.4, '#f1c27d');
  drawFrontHead(ctx, ix, iy, px, 0);
}

function drawCelebrating(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  options: PoseSpriteOptions,
): void {
  if (options.progress < 0.25) {
    drawStandingFront(ctx, ix, iy, options);
    return;
  }
  const hop =
    options.progress >= 0.35 && options.progress <= 0.65 ? options.px : 0;
  const shiftedIy = iy - hop;
  const { px, shirtColor } = options;
  frontRect(ctx, ix, shiftedIy, px, -1.5, 2.1, 1.2, 1.8, '#d8a466');
  frontRect(ctx, ix, shiftedIy, px, -1.7, 3.6, 1.5, 0.8, '#0f172a');
  frontRect(ctx, ix, shiftedIy, px, 0.3, 2.1, 1.2, 1.8, '#f1c27d');
  frontRect(ctx, ix, shiftedIy, px, 0.2, 3.6, 1.5, 0.8, '#0f172a');
  frontRect(ctx, ix, shiftedIy, px, -2.0, -2.0, 4.0, 3.5, '#061022');
  frontRect(ctx, ix, shiftedIy, px, -1.6, -1.6, 3.2, 2.8, shirtColor);
  frontRect(ctx, ix, shiftedIy, px, -1.8, 1.2, 3.6, 1.4, '#0f172a');
  frontRect(ctx, ix, shiftedIy, px, -2.9, -3.8, 1.0, 1.5, shirtColor);
  frontRect(ctx, ix, shiftedIy, px, -2.9, -5.0, 1.0, 1.4, '#f1c27d');
  frontRect(ctx, ix, shiftedIy, px, 1.9, -3.8, 1.0, 1.5, shirtColor);
  frontRect(ctx, ix, shiftedIy, px, 1.9, -5.0, 1.0, 1.4, '#f1c27d');
  drawFrontHead(ctx, ix, shiftedIy, px, 0);
}

function drawDisappointed(
  ctx: CanvasRenderingContext2D,
  ix: number,
  iy: number,
  options: PoseSpriteOptions,
): void {
  if (options.progress < 0.25) {
    drawStandingFront(ctx, ix, iy, options);
    return;
  }
  const { px, shirtColor } = options;
  frontRect(ctx, ix, iy, px, -1.5, 2.1, 1.2, 1.8, '#d8a466');
  frontRect(ctx, ix, iy, px, -1.7, 3.6, 1.5, 0.8, '#0f172a');
  frontRect(ctx, ix, iy, px, 0.3, 2.1, 1.2, 1.8, '#f1c27d');
  frontRect(ctx, ix, iy, px, 0.2, 3.6, 1.5, 0.8, '#0f172a');
  frontRect(ctx, ix, iy, px, -2.0, -1.5, 4.0, 3.2, '#061022');
  frontRect(ctx, ix, iy, px, -1.6, -1.1, 3.2, 2.6, shirtColor);
  frontRect(ctx, ix, iy, px, -1.8, 1.3, 3.6, 1.3, '#0f172a');
  frontRect(ctx, ix, iy, px, -2.6, -0.5, 1.0, 1.2, shirtColor);
  frontRect(ctx, ix, iy, px, -2.6, 0.3, 0.9, 1.5, '#f1c27d');
  frontRect(ctx, ix, iy, px, 1.6, -0.5, 1.0, 1.2, shirtColor);
  frontRect(ctx, ix, iy, px, 1.7, 0.3, 0.9, 1.5, '#f1c27d');
  drawFrontHead(ctx, ix, iy, px, 0.8);
}

export function drawPlayerPose(
  ctx: CanvasRenderingContext2D,
  cx: number,
  cy: number,
  options: PoseSpriteOptions,
): void {
  if (options.pose === 'run') {
    drawRunnerSprite(ctx, cx, cy, options);
    return;
  }
  const ix = Math.round(cx);
  const iy = Math.round(cy);
  drawRunnerShadow(ctx, ix, iy, options.px);
  switch (options.pose) {
    case 'stand_front':
      drawStandingFront(ctx, ix, iy, options);
      break;
    case 'celebrate':
      drawCelebrating(ctx, ix, iy, options);
      break;
    case 'disappointed':
      drawDisappointed(ctx, ix, iy, options);
      break;
  }
  drawNumberSuperscript(
    ctx,
    ix,
    iy,
    options.number,
    options.px,
    options.monoFont,
  );
}

export function drawBallSprite(
  ctx: CanvasRenderingContext2D,
  bx: number,
  by: number,
  bR: number,
  timeSeconds: number,
): void {
  // 5x5 pixel-art soccer ball scaled to bR
  const p = Math.max(1.5, Math.round((bR / 2.6) * 2) / 2);
  const ix = Math.round(bx);
  const iy = Math.round(by);

  function bRect(
    gx: number,
    gy: number,
    gw: number,
    gh: number,
    color: string,
  ) {
    ctx.fillStyle = color;
    ctx.fillRect(
      Math.round(ix + gx * p),
      Math.round(iy + gy * p),
      Math.max(1, Math.round(gw * p)),
      Math.max(1, Math.round(gh * p)),
    );
  }

  // Blocky pixel shadow under ball
  bRect(-2, 2.5, 4, 1, 'rgba(6, 16, 34, 0.42)');
  bRect(-1, 3.3, 2, 0.7, 'rgba(6, 16, 34, 0.28)');

  // Outer dark pixel outline (beveled 5x5 diamond-square)
  bRect(-1.5, -2.5, 3, 5, '#061022');
  bRect(-2.5, -1.5, 5, 3, '#061022');

  // White pixel core (3x3 + cross)
  bRect(-1.5, -1.5, 3, 3, BALL_COLOR);
  bRect(-0.5, -2.0, 1, 4, BALL_COLOR);
  bRect(-2.0, -0.5, 4, 1, BALL_COLOR);

  // Animated dark pixel panels (4-frame spin)
  const phase = Math.floor(timeSeconds * 6) % 4;
  if (phase === 0) {
    bRect(-1.2, -1.2, 1.1, 1.1, '#0f172a');
    bRect(0.3, 0.3, 1.1, 1.1, '#0f172a');
  } else if (phase === 1) {
    bRect(0.2, -1.2, 1.1, 1.1, '#0f172a');
    bRect(-1.2, 0.3, 1.1, 1.1, '#0f172a');
  } else if (phase === 2) {
    bRect(-0.5, -0.5, 1.1, 1.1, '#0f172a');
    bRect(-1.5, 0.6, 0.9, 0.9, '#0f172a');
  } else {
    bRect(-0.5, -0.5, 1.1, 1.1, '#0f172a');
    bRect(0.6, -1.4, 0.9, 0.9, '#0f172a');
  }
}
