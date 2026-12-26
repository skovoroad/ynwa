import type { MatchReplay, ReplayEvent, TargetCueKind } from '../api/types';
import { sampleReplayAt, type SampledFrame } from './replay';

export const MOVE_CUE_DURATION_MS = 400;
export const LAUNCH_CUE_DURATION_MS = 650;
export const CONTEST_RING_DURATION_MS = 500;
export const MOVE_CUE_ALPHA = 0.55;
export const LAUNCH_CUE_ALPHA = 0.78;
export const MOVE_TARGET_CHANGE_THRESHOLD_CM = 200;
export const MOVE_CUE_REPEAT_GAP_MS = 1500;

const MOVE_FADE_START_PROGRESS = 0.5;
const LAUNCH_FADE_START_PROGRESS = 0.75;

export interface CuePoint {
  x_cm: number;
  z_cm: number;
}

export interface ActiveTargetCue {
  kind: TargetCueKind;
  player_index: number;
  origin: CuePoint;
  target: CuePoint;
  progress: number;
  alpha: number;
}

export interface ActiveContestRing {
  player_index: number;
  progress: number;
  alpha: number;
}

type TargetCueEvent = Extract<ReplayEvent, { kind: 'target_cue' }>;
type PossessionContestEvent = Extract<
  ReplayEvent,
  { kind: 'possession_contest' }
>;

interface CueEventIndex {
  targetCues: TargetCueEvent[];
  launchOrigins: Map<TargetCueEvent, CuePoint | null>;
  contestEvents: PossessionContestEvent[];
}

const cueIndexCache = new WeakMap<MatchReplay, CueEventIndex>();

function coalesceMoveCues(events: TargetCueEvent[]): TargetCueEvent[] {
  const kept: TargetCueEvent[] = [];
  const lastMoveByPlayer = new Map<
    number,
    { target_x_cm: number; target_z_cm: number; timestamp_ms: number }
  >();
  for (const cue of events) {
    if (cue.cue_kind !== 'move') {
      kept.push(cue);
      continue;
    }
    const last = lastMoveByPlayer.get(cue.player_index);
    const targetChanged =
      !last ||
      Math.hypot(
        cue.target_x_cm - last.target_x_cm,
        cue.target_z_cm - last.target_z_cm,
      ) >= MOVE_TARGET_CHANGE_THRESHOLD_CM;
    const gapElapsed =
      !last || cue.timestamp_ms - last.timestamp_ms > MOVE_CUE_REPEAT_GAP_MS;
    lastMoveByPlayer.set(cue.player_index, {
      target_x_cm: cue.target_x_cm,
      target_z_cm: cue.target_z_cm,
      timestamp_ms: cue.timestamp_ms,
    });
    if (targetChanged || gapElapsed) {
      kept.push(cue);
    }
  }
  return kept;
}

function cueIndex(replay: MatchReplay): CueEventIndex {
  const cached = cueIndexCache.get(replay);
  if (cached) {
    return cached;
  }
  const rawTargetCues: TargetCueEvent[] = [];
  const contestEvents: PossessionContestEvent[] = [];
  for (const event of replay.events) {
    if (event.kind === 'target_cue') {
      rawTargetCues.push(event);
    } else if (event.kind === 'possession_contest') {
      contestEvents.push(event);
    }
  }
  rawTargetCues.sort((a, b) => a.timestamp_ms - b.timestamp_ms);
  contestEvents.sort((a, b) => a.timestamp_ms - b.timestamp_ms);
  const targetCues = coalesceMoveCues(rawTargetCues);
  const launchOrigins = new Map<TargetCueEvent, CuePoint | null>();
  for (const cue of targetCues) {
    if (cue.cue_kind !== 'launch') {
      continue;
    }
    const position = sampleReplayAt(replay, cue.timestamp_ms).players[
      cue.player_index
    ];
    launchOrigins.set(
      cue,
      position ? { x_cm: position.x_cm, z_cm: position.z_cm } : null,
    );
  }
  const index = { targetCues, launchOrigins, contestEvents };
  cueIndexCache.set(replay, index);
  return index;
}

function lowerBoundByTimestamp(
  events: Array<{ timestamp_ms: number }>,
  minTimestampMs: number,
): number {
  let low = 0;
  let high = events.length;
  while (low < high) {
    const mid = Math.floor((low + high) / 2);
    if (events[mid].timestamp_ms < minTimestampMs) {
      low = mid + 1;
    } else {
      high = mid;
    }
  }
  return low;
}

function cueDurationMs(kind: TargetCueKind): number {
  return kind === 'move' ? MOVE_CUE_DURATION_MS : LAUNCH_CUE_DURATION_MS;
}

function cueBaseAlpha(kind: TargetCueKind): number {
  return kind === 'move' ? MOVE_CUE_ALPHA : LAUNCH_CUE_ALPHA;
}

function clampProgress(progress: number): number {
  return Math.max(0, Math.min(1, progress));
}

function fadeFactor(progress: number, fadeStart: number): number {
  if (progress <= fadeStart) {
    return 1;
  }
  return Math.max(0, (1 - progress) / (1 - fadeStart));
}

function cueFadeFactor(kind: TargetCueKind, progress: number): number {
  return fadeFactor(
    progress,
    kind === 'move'
      ? MOVE_FADE_START_PROGRESS
      : LAUNCH_FADE_START_PROGRESS,
  );
}

function cueOrigin(
  frame: SampledFrame,
  cue: TargetCueEvent,
  launchOrigins: Map<TargetCueEvent, CuePoint | null>,
): CuePoint | null {
  if (cue.cue_kind === 'move') {
    const position = frame.players[cue.player_index];
    return position ? { x_cm: position.x_cm, z_cm: position.z_cm } : null;
  }
  return launchOrigins.get(cue) ?? null;
}

export function activeTargetCues(
  replay: MatchReplay,
  frame: SampledFrame,
  playTimeMs: number,
): ActiveTargetCue[] {
  const { targetCues, launchOrigins } = cueIndex(replay);
  const maxDuration = Math.max(MOVE_CUE_DURATION_MS, LAUNCH_CUE_DURATION_MS);
  const start = lowerBoundByTimestamp(targetCues, playTimeMs - maxDuration);
  const moves = new Map<number, ActiveTargetCue>();
  const launches: ActiveTargetCue[] = [];

  for (let index = start; index < targetCues.length; index += 1) {
    const cue = targetCues[index];
    if (cue.timestamp_ms > playTimeMs) {
      break;
    }
    const duration = cueDurationMs(cue.cue_kind);
    const age = playTimeMs - cue.timestamp_ms;
    if (age < 0 || age > duration) {
      continue;
    }
    const origin = cueOrigin(frame, cue, launchOrigins);
    if (!origin) {
      continue;
    }
    const progress = clampProgress(age / duration);
    const active: ActiveTargetCue = {
      kind: cue.cue_kind,
      player_index: cue.player_index,
      origin,
      target: { x_cm: cue.target_x_cm, z_cm: cue.target_z_cm },
      progress,
      alpha: cueBaseAlpha(cue.cue_kind) * cueFadeFactor(cue.cue_kind, progress),
    };
    if (cue.cue_kind === 'move') {
      moves.set(cue.player_index, active);
    } else {
      launches.push(active);
    }
  }

  return [...moves.values(), ...launches];
}

export function activeContestRings(
  replay: MatchReplay,
  playTimeMs: number,
): ActiveContestRing[] {
  const { contestEvents } = cueIndex(replay);
  const start = lowerBoundByTimestamp(
    contestEvents,
    playTimeMs - CONTEST_RING_DURATION_MS,
  );
  const rings: ActiveContestRing[] = [];
  for (let index = start; index < contestEvents.length; index += 1) {
    const event = contestEvents[index];
    if (event.timestamp_ms > playTimeMs) {
      break;
    }
    const age = playTimeMs - event.timestamp_ms;
    if (age < 0 || age > CONTEST_RING_DURATION_MS) {
      continue;
    }
    const progress = clampProgress(age / CONTEST_RING_DURATION_MS);
    const alpha = 1 - progress;
    rings.push({
      player_index: event.winner,
      progress,
      alpha,
    });
  }
  return rings;
}
