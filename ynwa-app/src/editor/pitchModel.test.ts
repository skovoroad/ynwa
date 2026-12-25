import { describe, expect, it } from 'vitest';
import type { PlayerHandlers, TeamDetails } from '../api/types';
import {
  GRID_COLUMNS,
  GRID_ROWS,
  ON_BALL_REQUIRED_KEYS,
  PITCH_MODES,
  SET_PIECE_KEYS,
  assignSetPieceTaker,
  findSetPieceTaker,
  formatGridCell,
  movePlayerPosition,
  parseGridCell,
} from './pitchModel';

function makeHandlers(): PlayerHandlers {
  return {
    i_have_ball: 'decision: stop',
    ball_is_free: 'decision: stop',
    team_has_ball: 'decision: stop',
    opponent_has_ball: 'decision: stop',
    i_have_set_piece: 'decision: stop',
    team_has_set_piece: 'decision: stop',
    opponent_has_set_piece: 'decision: stop',
  };
}

function setPiecePositions(
  overrides: Record<string, string> = {},
): Record<string, string> {
  return Object.fromEntries(
    SET_PIECE_KEYS.map((key) => [key, overrides[key] ?? 'B5']),
  );
}

function makePlayer(
  number: number,
  options: {
    play?: Record<string, string>;
    setPieces?: Record<string, string>;
  } = {},
) {
  return {
    number,
    name: `Player ${number}`,
    static_attributes: {
      reaction_rate: 50,
      speed_rate: 50,
      tackle_rate: 50,
      shot_power: 50,
      shot_accuracy: 50,
    },
    play_positions: { basic: 'B5', attack: 'C6', defence: 'A4', ...options.play },
    set_piece_positions: setPiecePositions(options.setPieces),
    handlers: makeHandlers(),
  };
}

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    preamble: 'let press_distance = 14',
    players: [
      makePlayer(1, {
        setPieces: Object.fromEntries(
          ON_BALL_REQUIRED_KEYS.map((key) => [key, 'on_ball']),
        ),
      }),
      makePlayer(9, {
        play: { basic: 'D20', attack: 'E22', defence: 'C18' },
        setPieces: Object.fromEntries(
          ON_BALL_REQUIRED_KEYS.map((key) => [key, 'M12']),
        ),
      }),
    ],
  };
}

describe('parseGridCell', () => {
  it.each<[string, { c: number; r: number } | null]>([
    ['A1', { c: 1, r: 1 }],
    ['Z40', { c: 26, r: 40 }],
    ['g24', { c: 7, r: 24 }],
    ['A0', null],
    ['A41', null],
    ['AA1', null],
    ['A1:B2', null],
    ['on_ball', null],
    ['', null],
  ])('parses %j as %j', (raw, expected) => {
    expect(parseGridCell(raw)).toEqual(expected);
  });
});

describe('formatGridCell', () => {
  it.each<[{ c: number; r: number }, string]>([
    [{ c: 1, r: 1 }, 'A1'],
    [{ c: 26, r: 40 }, 'Z40'],
    [{ c: 7, r: 24 }, 'G24'],
    [{ c: 0, r: 0 }, 'A1'],
    [{ c: 27, r: 41 }, 'Z40'],
  ])('formats %j as %s', (cell, expected) => {
    expect(formatGridCell(cell)).toBe(expected);
  });
});

describe('PITCH_MODES', () => {
  it('declares grid dimensions of 26 columns by 40 rows', () => {
    expect(GRID_COLUMNS).toBe(26);
    expect(GRID_ROWS).toBe(40);
  });

  it('covers all 10 real engine modes with exact keys and landmarks', () => {
    expect(PITCH_MODES).toHaveLength(10);

    const playModes = PITCH_MODES.filter((mode) => mode.kind === 'pair');
    expect(playModes.map((mode) => mode.id)).toEqual([
      'play_attack',
      'play_defence',
    ]);
    expect(
      playModes.map((mode) => ({
        id: mode.id,
        group: mode.group,
        baseKey: mode.kind === 'pair' ? mode.baseKey : null,
        shiftKey: mode.kind === 'pair' ? mode.shiftKey : null,
        tone: mode.tone,
        requiresOnBall: mode.requiresOnBall,
        ballLandmark: mode.ballLandmark,
      })),
    ).toEqual([
      {
        id: 'play_attack',
        group: 'play',
        baseKey: 'basic',
        shiftKey: 'attack',
        tone: 'attack',
        requiresOnBall: false,
        ballLandmark: null,
      },
      {
        id: 'play_defence',
        group: 'play',
        baseKey: 'basic',
        shiftKey: 'defence',
        tone: 'defense',
        requiresOnBall: false,
        ballLandmark: null,
      },
    ]);

    const setPieceModes = PITCH_MODES.filter(
      (mode) => mode.kind === 'set_piece',
    );
    expect(setPieceModes.map((mode) => mode.key).sort()).toEqual(
      [...SET_PIECE_KEYS].sort(),
    );
    expect(setPieceModes.map((mode) => mode.id)).toEqual([
      'kick_off_own',
      'kick_off_opp',
      'goal_kick_own',
      'goal_kick_opp',
      'corner_own_left',
      'corner_own_right',
      'corner_opp_left',
      'corner_opp_right',
    ]);

    expect(
      setPieceModes.map((mode) => ({
        id: mode.id,
        key: mode.kind === 'set_piece' ? mode.key : null,
        requiresOnBall: mode.requiresOnBall,
        ballLandmark: mode.ballLandmark,
      })),
    ).toEqual([
      {
        id: 'kick_off_own',
        key: 'kick off own',
        requiresOnBall: true,
        ballLandmark: { c: 13.5, r: 20.5 },
      },
      {
        id: 'kick_off_opp',
        key: 'kick off opp',
        requiresOnBall: false,
        ballLandmark: { c: 13.5, r: 20.5 },
      },
      {
        id: 'goal_kick_own',
        key: 'goal kick own',
        requiresOnBall: true,
        ballLandmark: { c: 13.5, r: 3 },
      },
      {
        id: 'goal_kick_opp',
        key: 'goal kick opp',
        requiresOnBall: false,
        ballLandmark: { c: 13.5, r: 38 },
      },
      {
        id: 'corner_own_left',
        key: 'corner own left',
        requiresOnBall: true,
        ballLandmark: { c: 1, r: 40 },
      },
      {
        id: 'corner_own_right',
        key: 'corner own right',
        requiresOnBall: true,
        ballLandmark: { c: 26, r: 40 },
      },
      {
        id: 'corner_opp_left',
        key: 'corner opp left',
        requiresOnBall: false,
        ballLandmark: { c: 1, r: 1 },
      },
      {
        id: 'corner_opp_right',
        key: 'corner opp right',
        requiresOnBall: false,
        ballLandmark: { c: 26, r: 1 },
      },
    ]);

    const ids = PITCH_MODES.map((mode) => mode.id);
    expect(new Set(ids).size).toBe(ids.length);
  });
});

describe('movePlayerPosition', () => {
  it('updates a play position immutably', () => {
    const team = makeTeam();

    const next = movePlayerPosition(team, 9, 'play', 'basic', { c: 10, r: 30 });

    expect(next).not.toBe(team);
    expect(next.players).not.toBe(team.players);
    expect(next.players[1]).not.toBe(team.players[1]);
    expect(next.players[1].play_positions.basic).toBe('J30');
    expect(next.players[1].play_positions.attack).toBe('E22');
    expect(team.players[1].play_positions.basic).toBe('D20');
  });

  it('updates a set-piece position immutably', () => {
    const team = makeTeam();

    const next = movePlayerPosition(team, 9, 'set_piece', 'corner own right', {
      c: 25,
      r: 39,
    });

    expect(next.players[1].set_piece_positions['corner own right']).toBe('Y39');
    expect(next.players[1].set_piece_positions['kick off own']).toBe('M12');
    expect(team.players[1].set_piece_positions['corner own right']).toBe('M12');
  });

  it('is a no-op when the target cell is unchanged', () => {
    const team = makeTeam();

    const samePlay = movePlayerPosition(team, 9, 'play', 'basic', { c: 4, r: 20 });
    const sameSetPiece = movePlayerPosition(
      team,
      9,
      'set_piece',
      'kick off opp',
      { c: 2, r: 5 },
    );
    const missingPlayer = movePlayerPosition(team, 77, 'play', 'basic', {
      c: 1,
      r: 1,
    });

    expect(samePlay).toBe(team);
    expect(sameSetPiece).toBe(team);
    expect(missingPlayer).toBe(team);
  });
});

describe('findSetPieceTaker', () => {
  it.each(SET_PIECE_KEYS)(
    'finds the on_ball player for %s or null',
    (key) => {
      const base = makeTeam();
      expect(findSetPieceTaker(base, key)).toBe(
        ON_BALL_REQUIRED_KEYS.includes(key as (typeof ON_BALL_REQUIRED_KEYS)[number])
          ? 1
          : null,
      );

      const reassigned: TeamDetails = {
        ...base,
        players: base.players.map((player) =>
          player.number === 1
            ? {
                ...player,
                set_piece_positions: {
                  ...player.set_piece_positions,
                  [key]: 'B5',
                },
              }
            : player.number === 9
              ? {
                  ...player,
                  set_piece_positions: {
                    ...player.set_piece_positions,
                    [key]: 'on_ball',
                  },
                }
              : player,
        ),
      };
      expect(findSetPieceTaker(reassigned, key)).toBe(9);
    },
  );
});

describe('assignSetPieceTaker', () => {
  it.each(ON_BALL_REQUIRED_KEYS)(
    'swaps the new taker into on_ball and moves the old taker onto the freed cell for %s',
    (key) => {
      const team = makeTeam();

      const next = assignSetPieceTaker(team, key, 9);

      expect(next).not.toBe(team);
      expect(findSetPieceTaker(next, key)).toBe(9);
      expect(next.players[1].set_piece_positions[key]).toBe('on_ball');
      expect(next.players[0].set_piece_positions[key]).toBe('M12');
      expect(next.players[0].set_piece_positions[key]).not.toBe('on_ball');

      expect(findSetPieceTaker(team, key)).toBe(1);
      expect(team.players[1].set_piece_positions[key]).toBe('M12');
      expect(team.players[0].set_piece_positions[key]).toBe('on_ball');
    },
  );

  it.each(ON_BALL_REQUIRED_KEYS)(
    'is a no-op when assigning the current taker for %s',
    (key) => {
      const team = makeTeam();

      const next = assignSetPieceTaker(team, key, 1);

      expect(next).toBe(team);
    },
  );

  it('returns the original team when the new taker does not exist', () => {
    const team = makeTeam();

    expect(assignSetPieceTaker(team, 'kick off own', 77)).toBe(team);
  });
});

describe('pitchModel boundary and defensive branches', () => {
  it.each(['play', 'set_piece'] as const)(
    'movePlayerPosition writes a previously missing %s key without mutating the source',
    (source) => {
      const team = makeTeam();

      const next = movePlayerPosition(team, 9, source, 'new key', {
        c: 2,
        r: 3,
      });

      expect(next).not.toBe(team);
      expect(next.players[1]).not.toBe(team.players[1]);
      if (source === 'play') {
        expect(next.players[1].play_positions['new key']).toBe('B3');
        expect(team.players[1].play_positions['new key']).toBeUndefined();
      } else {
        expect(next.players[1].set_piece_positions['new key']).toBe('B3');
        expect(team.players[1].set_piece_positions['new key']).toBeUndefined();
      }
    },
  );

  it('assignSetPieceTaker assigns a taker when the key has no previous on_ball player', () => {
    const team = makeTeam();
    team.players[0].set_piece_positions['kick off own'] = 'B5';

    const next = assignSetPieceTaker(team, 'kick off own', 9);

    expect(next).not.toBe(team);
    expect(findSetPieceTaker(next, 'kick off own')).toBe(9);
    expect(next.players[1].set_piece_positions['kick off own']).toBe('on_ball');
    expect(next.players[0].set_piece_positions['kick off own']).toBe('B5');
    expect(team.players[1].set_piece_positions['kick off own']).toBe('M12');
  });

  it.each(['', 'on_ball'])(
    'assignSetPieceTaker is a no-op when the new taker freed cell is %j',
    (freedCell) => {
      const team = makeTeam();
      team.players[1].set_piece_positions['kick off own'] = freedCell;

      const next = assignSetPieceTaker(team, 'kick off own', 9);

      expect(next).toBe(team);
    },
  );
});
