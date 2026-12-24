import type { TeamDetails } from '../api/types';

export const GRID_COLUMNS = 26;
export const GRID_ROWS = 40;

export const PLAY_POSITION_KEYS = ['basic', 'attack', 'defence'] as const;
export const SET_PIECE_KEYS = [
  'kick off own',
  'kick off opp',
  'goal kick own',
  'goal kick opp',
  'corner own left',
  'corner own right',
  'corner opp left',
  'corner opp right',
] as const;
export const ON_BALL_REQUIRED_KEYS = [
  'kick off own',
  'goal kick own',
  'corner own left',
  'corner own right',
] as const;

export type SetPieceKey = (typeof SET_PIECE_KEYS)[number];
export type PitchTone = 'attack' | 'defense';
export type PositionSource = 'play' | 'set_piece';

export interface GridCell {
  c: number;
  r: number;
}

export interface BallLandmark {
  c: number;
  r: number;
}

interface PitchModeBase {
  id: PitchModeId;
  group: 'play' | 'setpiece';
  tone: PitchTone;
  requiresOnBall: boolean;
}

interface PairPitchMode extends PitchModeBase {
  kind: 'pair';
  baseKey: 'basic';
  shiftKey: 'attack' | 'defence';
  requiresOnBall: false;
  ballLandmark: null;
}

export interface SetPiecePitchMode extends PitchModeBase {
  kind: 'set_piece';
  key: SetPieceKey;
  requiresOnBall: boolean;
  ballLandmark: BallLandmark;
}

export type PitchMode = PairPitchMode | SetPiecePitchMode;

export type PitchModeId =
  | 'play_attack'
  | 'play_defence'
  | 'kick_off_own'
  | 'kick_off_opp'
  | 'goal_kick_own'
  | 'goal_kick_opp'
  | 'corner_own_left'
  | 'corner_own_right'
  | 'corner_opp_left'
  | 'corner_opp_right';

export const PITCH_MODES: readonly PitchMode[] = [
  {
    id: 'play_attack',
    group: 'play',
    kind: 'pair',
    baseKey: 'basic',
    shiftKey: 'attack',
    tone: 'attack',
    requiresOnBall: false,
    ballLandmark: null,
  },
  {
    id: 'play_defence',
    group: 'play',
    kind: 'pair',
    baseKey: 'basic',
    shiftKey: 'defence',
    tone: 'defense',
    requiresOnBall: false,
    ballLandmark: null,
  },
  {
    id: 'kick_off_own',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'kick off own',
    tone: 'attack',
    requiresOnBall: true,
    ballLandmark: { c: 13.5, r: 20.5 },
  },
  {
    id: 'kick_off_opp',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'kick off opp',
    tone: 'defense',
    requiresOnBall: false,
    ballLandmark: { c: 13.5, r: 20.5 },
  },
  {
    id: 'goal_kick_own',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'goal kick own',
    tone: 'attack',
    requiresOnBall: true,
    ballLandmark: { c: 13.5, r: 3 },
  },
  {
    id: 'goal_kick_opp',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'goal kick opp',
    tone: 'defense',
    requiresOnBall: false,
    ballLandmark: { c: 13.5, r: 38 },
  },
  {
    id: 'corner_own_left',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'corner own left',
    tone: 'attack',
    requiresOnBall: true,
    ballLandmark: { c: 1, r: 40 },
  },
  {
    id: 'corner_own_right',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'corner own right',
    tone: 'attack',
    requiresOnBall: true,
    ballLandmark: { c: 26, r: 40 },
  },
  {
    id: 'corner_opp_left',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'corner opp left',
    tone: 'defense',
    requiresOnBall: false,
    ballLandmark: { c: 1, r: 1 },
  },
  {
    id: 'corner_opp_right',
    group: 'setpiece',
    kind: 'set_piece',
    key: 'corner opp right',
    tone: 'defense',
    requiresOnBall: false,
    ballLandmark: { c: 26, r: 1 },
  },
];

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

export function parseGridCell(raw: string): GridCell | null {
  const match = /^([A-Za-z])([1-9][0-9]?)$/.exec(raw);
  if (!match) {
    return null;
  }
  const c = match[1].toUpperCase().charCodeAt(0) - 64;
  const r = Number.parseInt(match[2], 10);
  if (c < 1 || c > GRID_COLUMNS || r < 1 || r > GRID_ROWS) {
    return null;
  }
  return { c, r };
}

export function formatGridCell(cell: GridCell): string {
  const c = clamp(Math.trunc(cell.c), 1, GRID_COLUMNS);
  const r = clamp(Math.trunc(cell.r), 1, GRID_ROWS);
  return `${String.fromCharCode(64 + c)}${r}`;
}

function cloneTeamDetails(team: TeamDetails): TeamDetails {
  return {
    team_id: team.team_id,
    display_name: team.display_name,
    skill_budget: team.skill_budget,
    preamble: team.preamble,
    players: team.players.map((player) => ({
      number: player.number,
      name: player.name,
      static_attributes: { ...player.static_attributes },
      play_positions: { ...player.play_positions },
      set_piece_positions: { ...player.set_piece_positions },
      handlers: { ...player.handlers },
    })),
  };
}

export function findSetPieceTaker(
  team: TeamDetails,
  key: SetPieceKey,
): number | null {
  const taker = team.players.find(
    (player) => player.set_piece_positions[key] === 'on_ball',
  );
  return taker ? taker.number : null;
}

export function movePlayerPosition(
  team: TeamDetails,
  playerNumber: number,
  source: PositionSource,
  key: string,
  cell: GridCell,
): TeamDetails {
  const current = team.players.find((player) => player.number === playerNumber);
  if (!current) {
    return team;
  }
  const formatted = formatGridCell(cell);
  const currentValue =
    source === 'play'
      ? current.play_positions[key]
      : current.set_piece_positions[key];
  if (currentValue === formatted) {
    return team;
  }

  const next = cloneTeamDetails(team);
  const target = next.players.find((player) => player.number === playerNumber)!;
  if (source === 'play') {
    target.play_positions[key] = formatted;
  } else {
    target.set_piece_positions[key] = formatted;
  }
  return next;
}

export function assignSetPieceTaker(
  team: TeamDetails,
  key: SetPieceKey,
  newTakerNumber: number,
): TeamDetails {
  const newTaker = team.players.find(
    (player) => player.number === newTakerNumber,
  );
  if (!newTaker) {
    return team;
  }
  const previousTakerNumber = findSetPieceTaker(team, key);
  if (previousTakerNumber === newTakerNumber) {
    return team;
  }
  const freedCell = newTaker.set_piece_positions[key];
  if (!freedCell || freedCell === 'on_ball') {
    return team;
  }

  const next = cloneTeamDetails(team);
  const nextNewTaker = next.players.find(
    (player) => player.number === newTakerNumber,
  )!;
  nextNewTaker.set_piece_positions[key] = 'on_ball';
  if (previousTakerNumber !== null) {
    const previousTaker = next.players.find(
      (player) => player.number === previousTakerNumber,
    )!;
    previousTaker.set_piece_positions[key] = freedCell;
  }
  return next;
}
