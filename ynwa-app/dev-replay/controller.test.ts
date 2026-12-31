import { describe, expect, it } from 'vitest';
import {
  advanceLinearTime,
  decreaseSpeed,
  DEFAULT_SPEED,
  formatSeconds,
  increaseSpeed,
  JUMP_INTERVAL_MS,
  jumpTime,
  SPEED_PRESETS,
  stepFrame,
} from './controller';

const DURATION_MS = 60_000;

describe('advanceLinearTime', () => {
  it('applies deltaMs * speed uniformly through setup and play stages', () => {
    const cases = [
      { currentMs: 1_000, deltaMs: 16, speed: 1, expected: 1_016 },
      { currentMs: 1_000, deltaMs: 16, speed: 0.25, expected: 1_004 },
      { currentMs: 19_990, deltaMs: 16, speed: 2, expected: 20_022 },
      { currentMs: 20_000, deltaMs: 16, speed: 2, expected: 20_032 },
      { currentMs: 40_000, deltaMs: 500, speed: 8, expected: 44_000 },
    ];

    for (const { currentMs, deltaMs, speed, expected } of cases) {
      expect(
        advanceLinearTime(currentMs, deltaMs, speed, DURATION_MS),
      ).toBeCloseTo(expected, 6);
    }
  });

  it('clamps to [0, durationMs] and ignores non-positive deltas', () => {
    expect(advanceLinearTime(59_990, 100, 2, DURATION_MS)).toBe(DURATION_MS);
    expect(advanceLinearTime(-500, 16, 1, DURATION_MS)).toBe(16);
    expect(advanceLinearTime(1_000, 0, 8, DURATION_MS)).toBe(1_000);
    expect(advanceLinearTime(1_000, -50, 8, DURATION_MS)).toBe(1_000);
    expect(advanceLinearTime(DURATION_MS, 100, 1, DURATION_MS)).toBe(
      DURATION_MS,
    );
    expect(advanceLinearTime(500, 100, 1, 0)).toBe(0);
  });
});

describe('speed presets', () => {
  it('steps through the 0.25x..8x presets', () => {
    let speed = DEFAULT_SPEED;
    expect(speed).toBe(1);
    speed = increaseSpeed(speed);
    expect(speed).toBe(2);
    speed = increaseSpeed(speed);
    expect(speed).toBe(4);
    speed = increaseSpeed(speed);
    expect(speed).toBe(8);
    speed = decreaseSpeed(speed);
    expect(speed).toBe(4);
    speed = decreaseSpeed(speed);
    expect(speed).toBe(2);
    speed = decreaseSpeed(speed);
    expect(speed).toBe(1);
    speed = decreaseSpeed(speed);
    expect(speed).toBe(0.5);
    speed = decreaseSpeed(speed);
    expect(speed).toBe(0.25);
    expect([...SPEED_PRESETS]).toEqual([0.25, 0.5, 1, 2, 4, 8]);
  });

  it('clamps at both bounds', () => {
    expect(increaseSpeed(8)).toBe(8);
    expect(increaseSpeed(100)).toBe(8);
    expect(decreaseSpeed(0.25)).toBe(0.25);
    expect(decreaseSpeed(0.01)).toBe(0.25);
  });
});

describe('stepFrame', () => {
  const frames = [
    { timestamp_ms: 0 },
    { timestamp_ms: 0 },
    { timestamp_ms: 16 },
    { timestamp_ms: 33 },
    { timestamp_ms: 33 },
    { timestamp_ms: 50 },
  ];

  it('steps to strictly previous/next frame timestamps', () => {
    expect(stepFrame(frames, 0, 1, 100)).toBe(16);
    expect(stepFrame(frames, 25, 1, 100)).toBe(33);
    expect(stepFrame(frames, 16, -1, 100)).toBe(0);
    expect(stepFrame(frames, 50, -1, 100)).toBe(33);
    expect(stepFrame(frames, 40, -1, 100)).toBe(33);
  });

  it('clamps at boundaries', () => {
    expect(stepFrame(frames, 50, 1, 100)).toBe(100);
    expect(stepFrame(frames, 0, -1, 100)).toBe(0);
    expect(stepFrame(frames, 100, 1, 100)).toBe(100);
  });

  it('handles empty frames and duplicates at the boundaries', () => {
    expect(stepFrame([], 30, 1, 100)).toBe(100);
    expect(stepFrame([], 30, -1, 100)).toBe(0);
    expect(stepFrame([{ timestamp_ms: 40 }, { timestamp_ms: 40 }], 40, 1, 100)).toBe(
      100,
    );
    expect(
      stepFrame([{ timestamp_ms: 40 }, { timestamp_ms: 40 }], 40, -1, 100),
    ).toBe(0);
  });
});

describe('jumpTime', () => {
  it('jumps by plus or minus two seconds and clamps', () => {
    expect(JUMP_INTERVAL_MS).toBe(2000);
    expect(jumpTime(10_000, 1, DURATION_MS)).toBe(12_000);
    expect(jumpTime(10_000, -1, DURATION_MS)).toBe(8_000);
    expect(jumpTime(59_500, 1, DURATION_MS)).toBe(DURATION_MS);
    expect(jumpTime(500, -1, DURATION_MS)).toBe(0);
    expect(jumpTime(-100, 1, DURATION_MS)).toBe(2_000);
  });
});

describe('formatSeconds', () => {
  it('formats elapsed time in seconds with one decimal place', () => {
    expect(formatSeconds(0)).toBe('0.0s');
    expect(formatSeconds(12_400)).toBe('12.4s');
    expect(formatSeconds(1_000)).toBe('1.0s');
    expect(formatSeconds(60_000)).toBe('60.0s');
    expect(formatSeconds(-50)).toBe('0.0s');
  });
});
