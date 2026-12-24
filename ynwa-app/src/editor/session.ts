import type {
  CheckTeamRequest,
  CheckTeamResult,
  HandlerId,
  PlayerSkillsUpdate,
  TeamDetails,
  TeamPlayer,
} from '../api/types';

export type CheckButtonState = 'idle' | 'checking' | 'ok' | 'error' | 'stale';

export interface EditorSessionState {
  savedTeam: TeamDetails;
  draftTeam: TeamDetails;
  isDirty: boolean;
  checkState: CheckButtonState;
  diagnostics: CheckTeamResult | null;
}

export interface RevertResult {
  state: EditorSessionState;
  shouldRecheck: boolean;
}

export interface EditorPaneContext {
  team: TeamDetails;
  selectedPlayerNumber: number;
  errorPlayerNumbers: ReadonlySet<number>;
  diagnostics: CheckTeamResult | null;
  checkState: CheckButtonState;
  onSelectPlayer: (playerNumber: number) => void;
  onPositionsChange: (team: TeamDetails) => void;
  onCodeChange: (team: TeamDetails) => void;
}

const HANDLER_IDS: HandlerId[] = [
  'i_have_ball',
  'ball_is_free',
  'team_has_ball',
  'opponent_has_ball',
  'i_have_set_piece',
  'team_has_set_piece',
  'opponent_has_set_piece',
];

function clonePlayer(player: TeamPlayer): TeamPlayer {
  return {
    number: player.number,
    name: player.name,
    static_attributes: { ...player.static_attributes },
    play_positions: { ...player.play_positions },
    set_piece_positions: { ...player.set_piece_positions },
    handlers: { ...player.handlers },
  };
}

export function getErrorPlayerNumbers(
  result: CheckTeamResult | null,
): Set<number> {
  const players = new Set<number>();
  if (!result) {
    return players;
  }
  for (const diagnostic of result.errors) {
    if (diagnostic.location.scope === 'handler') {
      players.add(diagnostic.location.player);
    }
  }
  return players;
}

export function cloneTeam(team: TeamDetails): TeamDetails {
  return {
    team_id: team.team_id,
    display_name: team.display_name,
    skill_budget: team.skill_budget,
    preamble: team.preamble,
    players: team.players.map(clonePlayer),
  };
}

export function toCheckTeamRequest(team: TeamDetails): CheckTeamRequest {
  return {
    preamble: team.preamble,
    players: team.players.map((player) => ({
      number: player.number,
      handlers: { ...player.handlers },
    })),
  };
}

function handlersChanged(
  saved: TeamDetails,
  draft: TeamDetails,
): boolean {
  if (saved.players.length !== draft.players.length) {
    return true;
  }
  for (const savedPlayer of saved.players) {
    const draftPlayer = draft.players.find(
      (candidate) => candidate.number === savedPlayer.number,
    );
    if (!draftPlayer) {
      return true;
    }
    for (const handlerId of HANDLER_IDS) {
      if (savedPlayer.handlers[handlerId] !== draftPlayer.handlers[handlerId]) {
        return true;
      }
    }
  }
  return false;
}

export function hasCodeChanged(saved: TeamDetails, draft: TeamDetails): boolean {
  if (saved.preamble !== draft.preamble) {
    return true;
  }
  return handlersChanged(saved, draft);
}

export function markPositionsEdited(
  state: EditorSessionState,
): EditorSessionState {
  return { ...state, isDirty: true };
}

export function markCodeEdited(
  state: EditorSessionState,
): EditorSessionState {
  return { ...state, isDirty: true, checkState: 'stale' };
}

export function applyCheckResult(
  state: EditorSessionState,
  result: CheckTeamResult,
): EditorSessionState {
  return {
    ...state,
    checkState: result.errors.length > 0 ? 'error' : 'ok',
    diagnostics: result,
  };
}

export function applyCheckFailure(
  state: EditorSessionState,
): EditorSessionState {
  return { ...state, checkState: 'stale' };
}

export function applySaveSuccess(
  state: EditorSessionState,
): EditorSessionState {
  return {
    ...state,
    savedTeam: cloneTeam(state.draftTeam),
    isDirty: false,
  };
}

export function applyRevert(state: EditorSessionState): RevertResult {
  const shouldRecheck = hasCodeChanged(state.draftTeam, state.savedTeam);
  return {
    shouldRecheck,
    state: {
      ...state,
      draftTeam: cloneTeam(state.savedTeam),
      isDirty: false,
    },
  };
}

function applySkillUpdates(
  team: TeamDetails,
  updatesByNumber: ReadonlyMap<number, PlayerSkillsUpdate['static_attributes']>,
): TeamDetails {
  const cloned = cloneTeam(team);
  return {
    ...cloned,
    players: cloned.players.map((player) => {
      const attributes = updatesByNumber.get(player.number);
      return attributes
        ? { ...player, static_attributes: { ...attributes } }
        : player;
    }),
  };
}

export function applySkillsSaved(
  state: EditorSessionState,
  updates: PlayerSkillsUpdate[],
): EditorSessionState {
  const updatesByNumber = new Map(
    updates.map((update) => [update.number, update.static_attributes]),
  );
  return {
    ...state,
    savedTeam: applySkillUpdates(state.savedTeam, updatesByNumber),
    draftTeam: applySkillUpdates(state.draftTeam, updatesByNumber),
  };
}
