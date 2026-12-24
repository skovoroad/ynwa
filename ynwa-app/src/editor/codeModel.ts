import type {
  CheckDiagnostic,
  CheckTeamResult,
  HandlerId,
  TeamDetails,
} from '../api/types';
import { cloneTeam } from './session';

export type HandlerGroup = 'play' | 'setpiece';

export interface HandlerEntry {
  id: HandlerId;
  group: HandlerGroup;
}

export const HANDLERS: readonly HandlerEntry[] = [
  { id: 'i_have_ball', group: 'play' },
  { id: 'ball_is_free', group: 'play' },
  { id: 'team_has_ball', group: 'play' },
  { id: 'opponent_has_ball', group: 'play' },
  { id: 'i_have_set_piece', group: 'setpiece' },
  { id: 'team_has_set_piece', group: 'setpiece' },
  { id: 'opponent_has_set_piece', group: 'setpiece' },
];

export interface DiagnosticLabels {
  preamble: string;
  line: (line: number) => string;
  player: (playerNumber: number) => string;
  handlers: Record<HandlerId, string>;
}

export function updatePlayerHandler(
  team: TeamDetails,
  playerNumber: number,
  handlerId: HandlerId,
  source: string,
): TeamDetails {
  const playerIndex = team.players.findIndex(
    (player) => player.number === playerNumber,
  );
  if (playerIndex === -1) {
    return team;
  }
  if (team.players[playerIndex].handlers[handlerId] === source) {
    return team;
  }
  const next = cloneTeam(team);
  next.players[playerIndex].handlers[handlerId] = source;
  return next;
}

export function updateTeamPreamble(
  team: TeamDetails,
  preamble: string,
): TeamDetails {
  if (team.preamble === preamble) {
    return team;
  }
  const next = cloneTeam(team);
  next.preamble = preamble;
  return next;
}

export function getHandlerPreview(source: string, emptyLabel: string): string {
  for (const line of source.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (trimmed.length > 0) {
      return trimmed;
    }
  }
  return emptyLabel;
}

export function getErrorHandlersForPlayer(
  diagnostics: CheckTeamResult | null,
  playerNumber: number,
): ReadonlySet<HandlerId> {
  const handlers = new Set<HandlerId>();
  if (!diagnostics) {
    return handlers;
  }
  for (const diagnostic of diagnostics.errors) {
    const { location } = diagnostic;
    if (location.scope === 'handler' && location.player === playerNumber) {
      handlers.add(location.handler);
    }
  }
  return handlers;
}

function formatLocation(
  diagnostic: CheckDiagnostic,
  labels: DiagnosticLabels,
): string {
  const { location } = diagnostic;
  if (location.scope === 'preamble') {
    return `${labels.preamble} · ${labels.line(diagnostic.line)}`;
  }
  return `${labels.player(location.player)} · ${labels.handlers[location.handler]} · ${labels.line(diagnostic.line)}`;
}

export function formatDiagnosticText(
  diagnostic: CheckDiagnostic,
  labels: DiagnosticLabels,
): string {
  return `${formatLocation(diagnostic, labels)}: ${diagnostic.message}`;
}
