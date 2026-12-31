// Manual Rust <-> TypeScript contract boundary: `ynwa-app/src-tauri/src/dto.rs` mirrors
// these types and error codes by hand. Consider cross-language codegen (`ts-rs` or
// `tauri-specta`) once the IPC surface grows.

export interface TeamSummary {
  team_id: string;
  display_name: string;
}

export type ApiErrorCode =
  | 'INVALID_INPUT'
  | 'STORAGE_ERROR'
  | 'SIMULATION_ERROR'
  | 'NOT_IMPLEMENTED';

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

// Team editor contracts mirror `ynwa-app/src-tauri/src/dto.rs` by hand.

export interface PlayerStaticAttributes {
  reaction_rate: number;
  speed_rate: number;
  tackle_rate: number;
  shot_power: number;
  shot_accuracy: number;
}

export type HandlerId =
  | 'i_have_ball'
  | 'ball_is_free'
  | 'team_has_ball'
  | 'opponent_has_ball'
  | 'i_have_set_piece'
  | 'team_has_set_piece'
  | 'opponent_has_set_piece';

export type TaskGroup = 'play' | 'setpiece';

export interface TaskTemplate {
  id: string;
  name: string;
  group: TaskGroup;
  description: string;
  code: string;
}

export type Task =
  | {
      kind: 'template';
      template_id: string;
      params: Record<string, string>;
    }
  | {
      kind: 'code';
      code: string;
    };

export interface PlayerTasks {
  i_have_ball: Task;
  ball_is_free: Task;
  team_has_ball: Task;
  opponent_has_ball: Task;
  i_have_set_piece: Task;
  team_has_set_piece: Task;
  opponent_has_set_piece: Task;
}

export interface TeamPlayer {
  number: number;
  name: string;
  static_attributes: PlayerStaticAttributes;
  play_positions: Record<string, string>;
  set_piece_positions: Record<string, string>;
  tasks: PlayerTasks;
}

export interface SkillCostEntry {
  value: number;
  step_cost: number;
  cumulative_cost: number;
}

export interface SkillBudgetRules {
  preset_budgets: Array<number | null>;
  cost_table: SkillCostEntry[];
}

export interface TeamDetails {
  team_id: string;
  display_name: string;
  skill_budget: number | null;
  players: TeamPlayer[];
}

export interface CheckTaskCodeRequest {
  code: string;
  player_number: number | null;
}

export type DiagnosticSeverity = 'error' | 'warning';

export interface CodeDiagnostic {
  severity: DiagnosticSeverity;
  line: number;
  col: number;
  message: string;
}

export interface CheckTaskCodeResult {
  errors: CodeDiagnostic[];
  warnings: CodeDiagnostic[];
}

export interface CheckTemplateRequest {
  description: string;
  code: string;
}

export interface CheckTemplateResult {
  errors: CodeDiagnostic[];
  warnings: CodeDiagnostic[];
}

export interface SaveTemplateRequest {
  id: string | null;
  name: string;
  group: TaskGroup;
  description: string;
  code: string;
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

export type ReplayStage = 'setup' | 'play';

export type TargetCueKind = 'move' | 'launch';

export type ReplayEvent =
  | {
      kind: 'stats_snapshot';
      timestamp_ms: number;
      team_stats: Array<Record<string, number>>;
    }
  | {
      kind: 'stage_change';
      timestamp_ms: number;
      stage: ReplayStage;
    }
  | {
      kind: 'target_cue';
      timestamp_ms: number;
      player_index: number;
      cue_kind: TargetCueKind;
      target_x_cm: number;
      target_z_cm: number;
    }
  | {
      kind: 'possession_contest';
      timestamp_ms: number;
      winner: number;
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
