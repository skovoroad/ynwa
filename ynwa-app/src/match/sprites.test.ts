import { describe, expect, it } from 'vitest';
import type { PlayerPose } from './reactions';
import { HOME_COLOR, drawPlayerPose } from './sprites';

interface RecordedFallRect {
  x: number;
  y: number;
  width: number;
  height: number;
  fillStyle: string;
}

function createMockContext() {
  const rects: RecordedFallRect[] = [];
  const style = { fillStyle: '', strokeStyle: '', lineWidth: 1, font: '', textAlign: '', textBaseline: '', lineJoin: '' };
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
    get lineJoin() {
      return style.lineJoin;
    },
    set lineJoin(value: string) {
      style.lineJoin = value;
    },
    fillRect: (x: number, y: number, width: number, height: number) => {
      rects.push({ x, y, width, height, fillStyle: String(style.fillStyle) });
    },
    strokeText: () => {},
    fillText: () => {},
  };
  return { ctx: ctx as unknown as CanvasRenderingContext2D, rects };
}

function renderPose(pose: PlayerPose, progress: number, facing = 'right') {
  const { ctx, rects } = createMockContext();
  drawPlayerPose(ctx, 100, 100, {
    shirtColor: HOME_COLOR,
    number: 8,
    phaseOffset: 0,
    facing: facing as 'left' | 'right' | 'front' | 'back',
    px: 4,
    stride: 0,
    monoFont: 'monospace',
    pose,
    progress,
  });
  return rects.filter((rect) => !rect.fillStyle.startsWith('rgba'));
}

function bounds(rects: RecordedFallRect[]) {
  const minX = Math.min(...rects.map((rect) => rect.x));
  const maxX = Math.max(...rects.map((rect) => rect.x + rect.width));
  const minY = Math.min(...rects.map((rect) => rect.y));
  const maxY = Math.max(...rects.map((rect) => rect.y + rect.height));
  return { minX, maxX, minY, maxY, width: maxX - minX, height: maxY - minY };
}

function colorBounds(rects: RecordedFallRect[], color: string) {
  return bounds(rects.filter((rect) => rect.fillStyle === color));
}

describe('drawPlayerPose reaction poses', () => {
  it('draws a symmetric front-facing standing pose distinct from side running', () => {
    const stand = renderPose('stand_front', 1);
    const run = renderPose('run', 1);

    expect(stand).not.toEqual(run);
    const shirt = colorBounds(stand, HOME_COLOR);
    expect(Math.abs(shirt.minX + shirt.maxX - 200)).toBeLessThanOrEqual(1);
  });

  it('celebrates with early front stance and later raised arms with a brief hop', () => {
    const stand = renderPose('stand_front', 1);
    const early = renderPose('celebrate', 0.1);
    const raised = renderPose('celebrate', 0.25);
    const hopping = renderPose('celebrate', 0.5);

    expect(early).toEqual(stand);
    expect(raised).not.toEqual(stand);
    expect(colorBounds(raised, HOME_COLOR).minY).toBeLessThan(
      colorBounds(stand, HOME_COLOR).minY,
    );
    expect(hopping).not.toEqual(raised);
  });

  it('shows disappointment with early front stance and later lowered head', () => {
    const stand = renderPose('stand_front', 1);
    const early = renderPose('disappointed', 0.1);
    const lowered = renderPose('disappointed', 0.5);

    expect(early).toEqual(stand);
    expect(lowered).not.toEqual(stand);
    expect(colorBounds(lowered, '#f1c27d').minY).toBeGreaterThan(
      colorBounds(stand, '#f1c27d').minY,
    );
  });
});
