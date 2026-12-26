import type { MatchReplay, ReplayEvent, ReplayStage } from '../api/types';

export type PlayerFacing = 'left' | 'right' | 'front' | 'back';

export interface SampledPlayer {
  x_cm: number;
  z_cm: number;
  facing: PlayerFacing;
  phase: 0 | 1;
  stride: 0 | 1;
}

// Distance a player must cover for the running sprite to switch legs.
export const STRIDE_LENGTH_CM = 200;

// Entering the vertical view uses the requested 90 +/- 10 degree cone;
// leaving it requires a wider 20 degree deviation to avoid flicker at the boundary.
const VERTICAL_VIEW_ENTER_RAD = ((90 - 10) * Math.PI) / 180;
const VERTICAL_VIEW_LEAVE_RAD = ((90 - 20) * Math.PI) / 180;

// Smooth movement over a short window of replay frames.
const FACING_WINDOW_RADIUS = 2;

// Ignore tiny displacement (quantization jitter, near-stops) and keep the last view.
const MIN_FACING_DISPLACEMENT_CM = 12;

interface ReplayMotion {
  distances: number[][];
  facings: PlayerFacing[][];
}

const replayMotionCache = new WeakMap<MatchReplay, ReplayMotion>();

function defaultFacing(teamIndex: number): PlayerFacing {
  return teamIndex === 1 ? 'left' : 'right';
}

function nextStabilizedFacing(
  current: PlayerFacing,
  dx: number,
  dz: number,
): PlayerFacing {
  const magnitude = Math.hypot(dx, dz);
  if (magnitude < MIN_FACING_DISPLACEMENT_CM) {
    return current;
  }
  const angleFromHorizontal = Math.atan2(Math.abs(dx), Math.abs(dz));
  const vertical = current === 'front' || current === 'back';
  const threshold = vertical
    ? VERTICAL_VIEW_LEAVE_RAD
    : VERTICAL_VIEW_ENTER_RAD;
  if (angleFromHorizontal >= threshold) {
    return dx > 0 ? 'front' : 'back';
  }
  return dz > 0 ? 'right' : 'left';
}

function replayMotion(replay: MatchReplay): ReplayMotion {
  const cached = replayMotionCache.get(replay);
  if (cached) {
    return cached;
  }
  const frames = replay.frames;
  const playerCount = replay.header.players.length;
  const distances = Array.from({ length: playerCount }, () =>
    new Array<number>(frames.length).fill(0),
  );
  for (let frameIndex = 1; frameIndex < frames.length; frameIndex += 1) {
    for (let playerIndex = 0; playerIndex < playerCount; playerIndex += 1) {
      const previous = frames[frameIndex - 1].players[playerIndex] ?? {
        x_cm: 0,
        z_cm: 0,
      };
      const current = frames[frameIndex].players[playerIndex] ?? previous;
      const distance = Math.hypot(
        current.x_cm - previous.x_cm,
        current.z_cm - previous.z_cm,
      );
      distances[playerIndex][frameIndex] =
        distances[playerIndex][frameIndex - 1] + distance;
    }
  }

  const intervalCount = Math.max(0, frames.length - 1);
  const facings = replay.header.players.map((player, playerIndex) => {
    let current = defaultFacing(player.team_index);
    const sequence: PlayerFacing[] = [];
    for (let interval = 0; interval < intervalCount; interval += 1) {
      const startFrame = Math.max(0, interval - FACING_WINDOW_RADIUS);
      const endFrame = Math.min(
        frames.length - 1,
        interval + FACING_WINDOW_RADIUS + 1,
      );
      const start = frames[startFrame].players[playerIndex] ?? {
        x_cm: 0,
        z_cm: 0,
      };
      const end = frames[endFrame].players[playerIndex] ?? start;
      current = nextStabilizedFacing(
        current,
        end.x_cm - start.x_cm,
        end.z_cm - start.z_cm,
      );
      sequence.push(current);
    }
    return sequence;
  });

  const motion = { distances, facings };
  replayMotionCache.set(replay, motion);
  return motion;
}

function facingAt(
  motion: ReplayMotion,
  playerIndex: number,
  frameIndex: number,
  teamIndex: number,
): PlayerFacing {
  const sequence = motion.facings[playerIndex];
  if (!sequence || sequence.length === 0) {
    return defaultFacing(teamIndex);
  }
  const index = Math.min(frameIndex, sequence.length - 1);
  return sequence[index];
}

export interface SampledFrame {
  players: SampledPlayer[];
  ball: { x_cm: number; z_cm: number };
  ball_owner: number | null;
}

export function sampleReplayAt(
  replay: MatchReplay,
  playTimeMs: number,
): SampledFrame {
  const { frames, header } = replay;
  if (frames.length === 0) {
    return {
      players: header.players.map((player) => ({
        x_cm: 0,
        z_cm: 0,
        facing: defaultFacing(player.team_index),
        phase: 0 as const,
        stride: 0 as const,
      })),
      ball: { x_cm: 0, z_cm: 0 },
      ball_owner: null,
    };
  }

  const clamped = Math.max(0, Math.min(playTimeMs, header.duration_ms));
  let lo = 0;
  let hi = frames.length - 1;
  while (lo < hi) {
    const mid = Math.ceil((lo + hi) / 2);
    if (frames[mid].timestamp_ms <= clamped) {
      lo = mid;
    } else {
      hi = mid - 1;
    }
  }

  const a = frames[lo];
  const b = frames[Math.min(lo + 1, frames.length - 1)];
  const span = b.timestamp_ms - a.timestamp_ms;
  const alpha = span > 0 ? (clamped - a.timestamp_ms) / span : 0;

  const motion = replayMotion(replay);
  const players = header.players.map((player, index) => {
    const from = a.players[index] ?? { x_cm: 0, z_cm: 0 };
    const to = b.players[index] ?? from;
    const dx = to.x_cm - from.x_cm;
    const dz = to.z_cm - from.z_cm;
    const segmentLength = Math.hypot(dx, dz);
    const moving = segmentLength > 1e-9;
    const distance =
      (motion.distances[index]?.[lo] ?? 0) + segmentLength * alpha;
    const stride = (Math.floor(distance / STRIDE_LENGTH_CM) % 2) as 0 | 1;
    return {
      x_cm: from.x_cm + dx * alpha,
      z_cm: from.z_cm + dz * alpha,
      facing: facingAt(motion, index, lo, player.team_index),
      phase: moving ? (1 as const) : (0 as const),
      stride,
    };
  });

  return {
    players,
    ball: {
      x_cm: a.ball.x_cm + (b.ball.x_cm - a.ball.x_cm) * alpha,
      z_cm: a.ball.z_cm + (b.ball.z_cm - a.ball.z_cm) * alpha,
    },
    ball_owner: a.ball_owner,
  };
}

type StatsSnapshotEvent = Extract<ReplayEvent, { kind: 'stats_snapshot' }>;
type StageChangeEvent = Extract<ReplayEvent, { kind: 'stage_change' }>;

interface ReplayEventIndex {
  statsEvents: StatsSnapshotEvent[];
  stageEvents: StageChangeEvent[];
}

const replayEventIndexCache = new WeakMap<MatchReplay, ReplayEventIndex>();
const SETUP_PLAYBACK_SPEED = 2;

function replayEventIndex(replay: MatchReplay): ReplayEventIndex {
  const cached = replayEventIndexCache.get(replay);
  if (cached) {
    return cached;
  }
  const statsEvents: StatsSnapshotEvent[] = [];
  const stageEvents: StageChangeEvent[] = [];
  for (const event of replay.events) {
    if (event.kind === 'stats_snapshot') {
      statsEvents.push(event);
    } else if (event.kind === 'stage_change') {
      stageEvents.push(event);
    }
  }
  const index = { statsEvents, stageEvents };
  replayEventIndexCache.set(replay, index);
  return index;
}

function scoreOf(event: StatsSnapshotEvent, teamIndex: number): number {
  const stats = event.team_stats[teamIndex];
  return Math.floor(stats?.['score'] ?? 0);
}

export function scoreAt(
  replay: MatchReplay,
  playTimeMs: number,
): [number, number] {
  const { statsEvents } = replayEventIndex(replay);
  let low = 0;
  let high = statsEvents.length - 1;
  let found: StatsSnapshotEvent | null = null;

  while (low <= high) {
    const mid = Math.floor((low + high) / 2);
    const event = statsEvents[mid];
    if (event.timestamp_ms <= playTimeMs) {
      found = event;
      low = mid + 1;
    } else {
      high = mid - 1;
    }
  }

  if (!found) {
    return [0, 0];
  }
  return [scoreOf(found, 0), scoreOf(found, 1)];
}

export function stageAt(
  replay: MatchReplay,
  playTimeMs: number,
): ReplayStage | null {
  const { stageEvents } = replayEventIndex(replay);
  let low = 0;
  let high = stageEvents.length - 1;
  let found: StageChangeEvent | null = null;

  while (low <= high) {
    const mid = Math.floor((low + high) / 2);
    const event = stageEvents[mid];
    if (event.timestamp_ms <= playTimeMs) {
      found = event;
      low = mid + 1;
    } else {
      high = mid - 1;
    }
  }

  return found ? found.stage : null;
}

function playbackSpeed(stage: ReplayStage | null): number {
  return stage === 'setup' ? SETUP_PLAYBACK_SPEED : 1;
}

export function advancePlayTime(
  replay: MatchReplay,
  currentMs: number,
  deltaMs: number,
): number {
  const duration = replay.header.duration_ms;
  const start = Math.max(0, Math.min(currentMs, duration));
  if (deltaMs <= 0 || start >= duration) {
    return start;
  }

  const { stageEvents } = replayEventIndex(replay);
  let time = start;
  let remaining = deltaMs;
  let speed = playbackSpeed(stageAt(replay, start));
  const firstTransition = stageEvents.findIndex(
    (event) => event.timestamp_ms > start,
  );

  for (
    let index = firstTransition === -1 ? stageEvents.length : firstTransition;
    index < stageEvents.length;
    index += 1
  ) {
    const change = stageEvents[index];
    if (change.timestamp_ms > duration) {
      break;
    }
    const distance = change.timestamp_ms - time;
    const wallTimeToBoundary = distance / speed;
    if (remaining < wallTimeToBoundary) {
      time += remaining * speed;
      remaining = 0;
      break;
    }
    remaining -= wallTimeToBoundary;
    time = change.timestamp_ms;
    speed = playbackSpeed(change.stage);
  }

  if (remaining > 0) {
    time += remaining * speed;
  }
  return Math.min(duration, time);
}

export function formatClock(ms: number): string {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000));
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = totalSeconds % 60;
  const pad = (value: number) => String(value).padStart(2, '0');
  return `${pad(minutes)}:${pad(seconds)}`;
}
