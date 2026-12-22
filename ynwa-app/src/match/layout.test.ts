import { describe, expect, it } from 'vitest';
import { computePitchSize } from './layout';

const FIELD_WIDTH_CM = 6800;
const FIELD_LENGTH_CM = 10500;
const FIELD_ASPECT = FIELD_LENGTH_CM / FIELD_WIDTH_CM;

function size(availW: number, availH: number) {
  return computePitchSize(
    availW,
    availH,
    FIELD_WIDTH_CM,
    FIELD_LENGTH_CM,
  );
}

describe('computePitchSize', () => {
  it('fills full height on wide 16:9 viewports leaving a positive right panel', () => {
    const result = size(1600, 900);

    expect(result.height).toBe(900);
    expect(result.width).toBeLessThan(1600);
    expect(1600 - result.width).toBeGreaterThan(0);
    expect(result.pitchW).toBeGreaterThan(0);
    expect(result.pitchH).toBeGreaterThan(0);
    expect(result.pitchW / result.pitchH).toBeCloseTo(FIELD_ASPECT, 5);
  });

  it('collapses the right panel to zero exactly at the full-height width threshold', () => {
    const fullHeight = size(4000, 720);

    const atThreshold = size(fullHeight.width, 720);

    expect(atThreshold.height).toBe(720);
    expect(atThreshold.width).toBeCloseTo(fullHeight.width, 6);
    expect(fullHeight.width - atThreshold.width).toBeCloseTo(0, 6);
  });

  it('shrinks the pitch proportionally on narrow viewports without overflow', () => {
    const fullHeight = size(4000, 720);
    const narrowWidths = [fullHeight.width - 1, fullHeight.width - 100, 640];

    for (const availW of narrowWidths) {
      const result = size(availW, 720);

      expect(result.width).toBeLessThanOrEqual(availW);
      expect(result.height).toBeLessThanOrEqual(720);
      expect(result.width).toBeCloseTo(availW, 6);
      expect(availW - result.width).toBeCloseTo(0, 6);
      expect(result.height).toBeLessThan(720);
      expect(result.pitchW / result.pitchH).toBeCloseTo(FIELD_ASPECT, 5);
    }
  });

  it('reserves enough horizontal padding for the goal net depth on large viewports', () => {
    const cases: Array<[number, number]> = [
      [1000, 400],
      [1600, 900],
      [1600, 1200],
      [2400, 1600],
    ];

    for (const [availW, availH] of cases) {
      const result = size(availW, availH);
      const goalDepthPx = (250 / FIELD_LENGTH_CM) * result.pitchW;
      expect(
        result.padX,
        `padX for ${availW}x${availH} viewport`,
      ).toBeGreaterThanOrEqual(goalDepthPx + 2);
    }
  });

  it('handles zero, negative, and tiny container bounds safely', () => {
    const zeroCases: Array<[number, number]> = [
      [0, 0],
      [800, 0],
      [0, 600],
      [-100, 400],
      [800, -20],
    ];
    for (const [availW, availH] of zeroCases) {
      const result = size(availW, availH);
      expect(result).toEqual({
        width: 0,
        height: 0,
        padX: 0,
        padY: 0,
        pitchW: 0,
        pitchH: 0,
      });
    }

    for (const [availW, availH] of [
      [10, 10],
      [1, 1],
      [3, 50],
      [50, 3],
    ]) {
      const result = size(availW, availH);
      expect(Number.isFinite(result.width)).toBe(true);
      expect(Number.isFinite(result.height)).toBe(true);
      expect(result.width).toBeGreaterThanOrEqual(0);
      expect(result.height).toBeGreaterThanOrEqual(0);
      expect(result.width).toBeLessThanOrEqual(availW + 1e-9);
      expect(result.height).toBeLessThanOrEqual(availH + 1e-9);
      expect(result.pitchW).toBeGreaterThanOrEqual(0);
      expect(result.pitchH).toBeGreaterThanOrEqual(0);
    }
  });
});
