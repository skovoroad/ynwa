export const SPEED_PRESETS: readonly number[] = [0.25, 0.5, 1, 2, 4, 8];
export const DEFAULT_SPEED = 1;
export const JUMP_INTERVAL_MS = 2000;

function clampTime(timeMs: number, durationMs: number): number {
  return Math.max(0, Math.min(durationMs, timeMs));
}

function nonNegativeDuration(durationMs: number): number {
  return Math.max(0, durationMs);
}

export function advanceLinearTime(
  currentMs: number,
  deltaMs: number,
  speed: number,
  durationMs: number,
): number {
  const duration = nonNegativeDuration(durationMs);
  const start = clampTime(currentMs, duration);
  if (deltaMs <= 0 || start >= duration || speed <= 0) {
    return start;
  }
  return clampTime(start + deltaMs * speed, duration);
}

export function increaseSpeed(speed: number): number {
  const next = SPEED_PRESETS.find((preset) => preset > speed);
  return next ?? SPEED_PRESETS[SPEED_PRESETS.length - 1];
}

export function decreaseSpeed(speed: number): number {
  for (let index = SPEED_PRESETS.length - 1; index >= 0; index -= 1) {
    if (SPEED_PRESETS[index] < speed) {
      return SPEED_PRESETS[index];
    }
  }
  return SPEED_PRESETS[0];
}

export function stepFrame(
  frames: readonly { timestamp_ms: number }[],
  currentMs: number,
  direction: -1 | 1,
  durationMs: number,
): number {
  const duration = nonNegativeDuration(durationMs);
  const current = clampTime(currentMs, duration);
  if (direction > 0) {
    for (const frame of frames) {
      if (frame.timestamp_ms > current) {
        return clampTime(frame.timestamp_ms, duration);
      }
    }
    return duration;
  }
  for (let index = frames.length - 1; index >= 0; index -= 1) {
    if (frames[index].timestamp_ms < current) {
      return clampTime(frames[index].timestamp_ms, duration);
    }
  }
  return 0;
}

export function jumpTime(
  currentMs: number,
  direction: -1 | 1,
  durationMs: number,
): number {
  const duration = nonNegativeDuration(durationMs);
  const start = clampTime(currentMs, duration);
  return clampTime(start + direction * JUMP_INTERVAL_MS, duration);
}

export function formatSeconds(ms: number): string {
  return `${(Math.max(0, ms) / 1000).toFixed(1)}s`;
}
