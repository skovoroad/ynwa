import { describe, expect, it } from 'vitest';
import type {
  CheckDiagnostic,
  CheckTeamResult,
  HandlerId,
  PlayerHandlers,
  TeamDetails,
} from '../api/types';
import { messages } from '../i18n';
import {
  HANDLERS,
  formatDiagnosticText,
  getErrorHandlersForPlayer,
  getHandlerPreview,
  updatePlayerHandler,
  updateTeamPreamble,
  type DiagnosticLabels,
} from './codeModel';

const HANDLER_IDS: HandlerId[] = [
  'i_have_ball',
  'ball_is_free',
  'team_has_ball',
  'opponent_has_ball',
  'i_have_set_piece',
  'team_has_set_piece',
  'opponent_has_set_piece',
];

function makeHandlers(): PlayerHandlers {
  return {
    i_have_ball: 'decision: shoot_to_goal',
    ball_is_free: 'decision: chase_ball',
    team_has_ball: 'decision: run_to attack_position',
    opponent_has_ball: 'decision: defend',
    i_have_set_piece: 'decision: pass_to teammate 9',
    team_has_set_piece: 'decision: run_to attack_position',
    opponent_has_set_piece: 'decision: defend',
  };
}

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    preamble: 'let attack_speed = 2',
    players: [
      {
        number: 1,
        name: 'Keeper',
        static_attributes: {
          reaction_rate: 80,
          speed_rate: 50,
          tackle_rate: 40,
          shot_power: 30,
          shot_accuracy: 20,
        },
        play_positions: { basic: 'K1' },
        set_piece_positions: { 'kick off own': 'on_ball' },
        handlers: makeHandlers(),
      },
      {
        number: 9,
        name: 'Striker',
        static_attributes: {
          reaction_rate: 90,
          speed_rate: 85,
          tackle_rate: 35,
          shot_power: 95,
          shot_accuracy: 88,
        },
        play_positions: { basic: 'B20' },
        set_piece_positions: { 'kick off opp': 'C15' },
        handlers: makeHandlers(),
      },
    ],
  };
}

function diagnosticLabels(): DiagnosticLabels {
  return {
    preamble: messages.editor.code.diagnostic.preamble,
    line: messages.editor.code.diagnostic.line,
    player: messages.editor.code.diagnostic.player,
    handlers: messages.editor.code.handlers,
  };
}

describe('HANDLERS', () => {
  it('lists exactly 4 play handlers followed by 3 set-piece handlers in display order', () => {
    expect(HANDLERS.map((handler) => handler.id)).toEqual(HANDLER_IDS);
    expect(HANDLERS.map((handler) => handler.group)).toEqual([
      'play',
      'play',
      'play',
      'play',
      'setpiece',
      'setpiece',
      'setpiece',
    ]);
  });
});

describe('updatePlayerHandler', () => {
  it.each<[HandlerId]>(
    HANDLER_IDS.map((handlerId) => [handlerId]),
  )('updates %s immutably without mutating the source team', (handlerId) => {
    const team = makeTeam();
    const updated = updatePlayerHandler(team, 9, handlerId, 'decision: stop');

    expect(updated).not.toBe(team);
    expect(updated.players).not.toBe(team.players);
    expect(updated.players[1]).not.toBe(team.players[1]);
    expect(updated.players[1].handlers).not.toBe(team.players[1].handlers);
    expect(updated.players[1].handlers[handlerId]).toBe('decision: stop');
    expect(team.players[1].handlers[handlerId]).not.toBe('decision: stop');
    expect(updated.preamble).toBe(team.preamble);
    expect(updated.players[0].handlers).toEqual(team.players[0].handlers);
  });

  it.each<[HandlerId]>(
    HANDLER_IDS.map((handlerId) => [handlerId]),
  )('returns the same team when the %s source is unchanged',
    (handlerId) => {
      const team = makeTeam();
      const updated = updatePlayerHandler(
        team,
        9,
        handlerId,
        team.players[1].handlers[handlerId],
      );

      expect(updated).toBe(team);
    },
  );

  it('returns the same team when the player does not exist', () => {
    const team = makeTeam();
    const updated = updatePlayerHandler(team, 99, 'i_have_ball', 'decision: stop');

    expect(updated).toBe(team);
  });
});

describe('updateTeamPreamble', () => {
  it('updates the preamble immutably', () => {
    const team = makeTeam();
    const updated = updateTeamPreamble(team, 'let press_distance = 10');

    expect(updated).not.toBe(team);
    expect(updated.players).not.toBe(team.players);
    expect(updated.players[0]).not.toBe(team.players[0]);
    expect(updated.players[0].handlers).not.toBe(team.players[0].handlers);
    expect(updated.preamble).toBe('let press_distance = 10');
    expect(team.preamble).toBe('let attack_speed = 2');
  });

  it('returns the same team when the preamble is unchanged', () => {
    const team = makeTeam();
    const updated = updateTeamPreamble(team, team.preamble);

    expect(updated).toBe(team);
  });
});

describe('getHandlerPreview', () => {
  it.each<[string, string, string]>([
    ['single line', 'decision: shoot_to_goal', 'decision: shoot_to_goal'],
    ['leading blank lines', '\n  \n\tdecision: pass\nmore', 'decision: pass'],
    ['CRLF line endings', '\r\n  decision: press\r\nmore', 'decision: press'],
    ['trims surrounding whitespace', '  decision: defend  \nmore', 'decision: defend'],
    ['whitespace-only source', '   \n\t\n  ', 'EMPTY'],
    ['empty source', '', 'EMPTY'],
  ])('returns the first non-empty trimmed line for %s', (_label, source, expected) => {
    expect(getHandlerPreview(source, 'EMPTY')).toBe(expected);
  });
});

describe('getErrorHandlersForPlayer', () => {
  function handlerError(
    player: number,
    handler: HandlerId,
    severity: 'error' | 'warning' = 'error',
  ): CheckDiagnostic {
    return {
      location: { scope: 'handler', player, handler },
      severity,
      line: 2,
      col: 1,
      message: 'bad code',
    };
  }

  it('collects only handler errors for the target player', () => {
    const result: CheckTeamResult = {
      errors: [
        handlerError(9, 'i_have_ball'),
        handlerError(9, 'opponent_has_set_piece'),
        handlerError(7, 'ball_is_free'),
        {
          location: { scope: 'preamble' },
          severity: 'error',
          line: 1,
          col: 1,
          message: 'preamble error',
        },
      ],
      warnings: [handlerError(9, 'team_has_ball', 'warning')],
    };

    expect(getErrorHandlersForPlayer(result, 9)).toEqual(
      new Set<HandlerId>(['i_have_ball', 'opponent_has_set_piece']),
    );
  });

  it('returns an empty set for null diagnostics and for players without errors', () => {
    expect(getErrorHandlersForPlayer(null, 9)).toEqual(new Set<HandlerId>());
    expect(
      getErrorHandlersForPlayer({ errors: [], warnings: [] }, 9),
    ).toEqual(new Set<HandlerId>());
  });
});

describe('formatDiagnosticText', () => {
  const labels = diagnosticLabels();

  it.each<'error' | 'warning'>(['error', 'warning'])(
    'formats a preamble %s diagnostic with the localized location prefix',
    (severity) => {
      const diagnostic: CheckDiagnostic = {
        location: { scope: 'preamble' },
        severity,
        line: 3,
        col: 5,
        message: 'unexpected token',
      };

      expect(formatDiagnosticText(diagnostic, labels)).toBe(
        `${labels.preamble} · ${labels.line(3)}: unexpected token`,
      );
    },
  );

  it.each<[HandlerId, number, 'error' | 'warning']>(
    HANDLER_IDS.flatMap((handlerId, index) => [
      [handlerId, 1 + index, 'error'] as [
        HandlerId,
        number,
        'error' | 'warning',
      ],
      [handlerId, 1 + index, 'warning'] as [
        HandlerId,
        number,
        'error' | 'warning',
      ],
    ]),
  )(
    'formats a handler %s diagnostic for player #%i with severity %s',
    (handlerId, playerNumber, severity) => {
      const diagnostic: CheckDiagnostic = {
        location: { scope: 'handler', player: playerNumber, handler: handlerId },
        severity,
        line: 1,
        col: 1,
        message: 'unknown identifier',
      };

      expect(formatDiagnosticText(diagnostic, labels)).toBe(
        `${labels.player(playerNumber)} · ${labels.handlers[handlerId]} · ${labels.line(1)}: unknown identifier`,
      );
    },
  );

  it.each([1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])(
    'zero-pads player %i in the localized player prefix',
    (playerNumber) => {
      expect(labels.player(playerNumber)).toContain(
        `#${String(playerNumber).padStart(2, '0')}`,
      );
    },
  );

  it('has distinct non-empty localized labels for all handlers', () => {
    const names = HANDLER_IDS.map((handlerId) => labels.handlers[handlerId]);

    for (const name of names) {
      expect(typeof name).toBe('string');
      expect(name.trim().length).toBeGreaterThan(0);
    }
    expect(new Set(names).size).toBe(HANDLER_IDS.length);
  });
});
