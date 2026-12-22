// Manual Rust <-> TypeScript contract boundary: `ynwa-app/src-tauri/src/dto.rs` mirrors
// these types and error codes by hand. Consider cross-language codegen (`ts-rs` or
// `tauri-specta`) once the IPC surface grows.

export interface TeamSummary {
  team_id: string;
  display_name: string;
}

export type ApiErrorCode = 'STORAGE_ERROR' | 'SIMULATION_ERROR' | 'NOT_IMPLEMENTED';

export interface ApiError {
  code: string;
  message: string;
}

export function isApiError(error: unknown): error is ApiError {
  return (
    typeof error === 'object' &&
    error !== null &&
    'code' in error &&
    typeof error.code === 'string' &&
    'message' in error &&
    typeof error.message === 'string'
  );
}

// MatchReplay and its nested replay types mirror `ynwa-replay-format/src/lib.rs`
// by hand for the frontend IPC boundary.

export interface ReplayTeam {
  team_id: string;
  display_name: string;
}

export interface ReplayPlayer {
  team_index: number;
  number: number;
  name: string;
}

export type ReplayZoneGeometry =
  | {
      kind: 'rectangle';
      min_x_cm: number;
      min_z_cm: number;
      max_x_cm: number;
      max_z_cm: number;
    }
  | {
      kind: 'circle';
      center_x_cm: number;
      center_z_cm: number;
      radius_cm: number;
    }
  | {
      kind: 'arc';
      center_x_cm: number;
      center_z_cm: number;
      radius_cm: number;
      start_angle_rad: number;
      end_angle_rad: number;
    }
  | {
      kind: 'point';
      x_cm: number;
      z_cm: number;
    };

export interface ReplayZone {
  name: string;
  team_index: number | null;
  geometry: ReplayZoneGeometry;
}

export interface ReplayPlayerPos {
  x_cm: number;
  z_cm: number;
}

export interface ReplayBallPos {
  x_cm: number;
  y_cm: number;
  z_cm: number;
}

export interface ReplayFrame {
  timestamp_ms: number;
  players: ReplayPlayerPos[];
  ball: ReplayBallPos;
  ball_owner: number | null;
}

export type ReplayEvent = {
  kind: 'stats_snapshot';
  timestamp_ms: number;
  team_stats: Array<Record<string, number>>;
};

export interface ReplayHeader {
  width_cm: number;
  length_cm: number;
  sample_rate_hz: number;
  duration_ms: number;
  teams: ReplayTeam[];
  players: ReplayPlayer[];
  zones: ReplayZone[];
}

export interface MatchReplay {
  header: ReplayHeader;
  frames: ReplayFrame[];
  events: ReplayEvent[];
}
