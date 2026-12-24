import { describe, expect, it } from 'vitest';
import type {
  CheckDiagnostic,
  CheckTeamResult,
  HandlerId,
  PlayerHandlers,
  TeamDetails,
} from '../api/types';
import {
  applyCheckFailure,
  applyCheckResult,
  applyRevert,
  applySaveSuccess,
  applySkillsSaved,
  cloneTeam,
  getErrorPlayerNumbers,
  hasCodeChanged,
  markCodeEdited,
  markPositionsEdited,
  toCheckTeamRequest,
  type CheckButtonState,
  type EditorSessionState,
} from './session';

const HANDLER_IDS: HandlerId[] = [
  'i_have_ball',
  'ball_is_free',
  'team_has_ball',
  'opponent_has_ball',
  'i_have_set_piece',
  'team_has_set_piece',
  'opponent_has_set_piece',
];

const CHECK_STATES: CheckButtonState[] = [
  'idle',
  'checking',
  'ok',
  'error',
  'stale',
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
        play_positions: { basic: 'K1', attack: 'K2' },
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
        play_positions: { basic: 'B20', defence: 'A18' },
        set_piece_positions: { 'kick off opp': 'C15' },
        handlers: {
          ...makeHandlers(),
          i_have_ball: 'decision: pass_to teammate 7',
        },
      },
    ],
  };
}

function makeState(
  checkState: CheckButtonState = 'idle',
  overrides: Partial<EditorSessionState> = {},
): EditorSessionState {
  const savedTeam = makeTeam();
  return {
    savedTeam,
    draftTeam: cloneTeam(savedTeam),
    isDirty: false,
    checkState,
    diagnostics: null,
    ...overrides,
  };
}

function diagnostic(severity: 'error' | 'warning'): CheckDiagnostic {
  return {
    location: { scope: 'preamble' },
    severity,
    line: 1,
    col: 1,
    message: `${severity} at 1:1`,
  };
}

function checkResult(
  errors: CheckDiagnostic[] = [],
  warnings: CheckDiagnostic[] = [],
): CheckTeamResult {
  return { errors, warnings };
}

describe('cloneTeam', () => {
  it('deeply isolates players, positions, attributes, and handlers from the source', () => {
    const original = makeTeam();
    const clone = cloneTeam(original);

    expect(clone).toEqual(original);
    expect(clone).not.toBe(original);
    expect(clone.skill_budget).toBe(500);
    expect(clone.players).not.toBe(original.players);
    expect(clone.players[0]).not.toBe(original.players[0]);
    expect(clone.players[0].handlers).not.toBe(original.players[0].handlers);
    expect(clone.players[0].static_attributes).not.toBe(
      original.players[0].static_attributes,
    );
    expect(clone.players[0].play_positions).not.toBe(
      original.players[0].play_positions,
    );
    expect(clone.players[0].set_piece_positions).not.toBe(
      original.players[0].set_piece_positions,
    );

    clone.preamble = 'changed preamble';
    clone.players[0].name = 'Changed';
    clone.players[0].play_positions.basic = 'Z40';
    clone.players[0].set_piece_positions['kick off own'] = 'A1';
    clone.players[0].static_attributes.speed_rate = 99;
    clone.players[0].handlers.i_have_ball = 'decision: stop';
    clone.players[1].play_positions.basic = 'A1';
    clone.players.push({
      ...clone.players[0],
      number: 11,
    });

    expect(original.preamble).toBe('let attack_speed = 2');
    expect(original.players).toHaveLength(2);
    expect(original.players[0].name).toBe('Keeper');
    expect(original.players[0].play_positions.basic).toBe('K1');
    expect(original.players[0].set_piece_positions['kick off own']).toBe(
      'on_ball',
    );
    expect(original.players[0].static_attributes.speed_rate).toBe(50);
    expect(original.players[0].handlers.i_have_ball).toBe(
      'decision: shoot_to_goal',
    );
    expect(original.players[1].play_positions.basic).toBe('B20');
  });
});

describe('toCheckTeamRequest', () => {
  it('projects only preamble and each player number with copied handlers', () => {
    const team = makeTeam();

    const request = toCheckTeamRequest(team);

    expect(request).toEqual({
      preamble: team.preamble,
      players: team.players.map((player) => ({
        number: player.number,
        handlers: player.handlers,
      })),
    });
    expect(request.players[0]).not.toBe(team.players[0]);
    expect(request.players[0].handlers).not.toBe(team.players[0].handlers);
    expect(Object.keys(request.players[0]).sort()).toEqual(['handlers', 'number']);

    request.players[0].handlers.i_have_ball = 'decision: changed';
    expect(team.players[0].handlers.i_have_ball).toBe(
      'decision: shoot_to_goal',
    );
  });
});

describe('hasCodeChanged', () => {
  it('returns false when saved and draft are identical', () => {
    const saved = makeTeam();
    const draft = cloneTeam(saved);

    expect(hasCodeChanged(saved, draft)).toBe(false);
  });

  it('returns true when the preamble changes', () => {
    const saved = makeTeam();
    const draft = cloneTeam(saved);
    draft.preamble = 'let attack_speed = 3';

    expect(hasCodeChanged(saved, draft)).toBe(true);
  });

  it.each(HANDLER_IDS)(
    'returns true when the %s handler changes',
    (handlerId) => {
      const saved = makeTeam();
      const draft = cloneTeam(saved);
      draft.players[1].handlers[handlerId] = 'decision: changed';

      expect(hasCodeChanged(saved, draft)).toBe(true);
    },
  );

  it.each<[string, (team: TeamDetails) => void]>([
    [
      'a play position',
      (team) => {
        team.players[0].play_positions.basic = 'A1';
      },
    ],
    [
      'a set piece position',
      (team) => {
        team.players[0].set_piece_positions['kick off own'] = 'A2';
      },
    ],
    [
      'a player name',
      (team) => {
        team.players[0].name = 'Renamed';
      },
    ],
    [
      'a static attribute',
      (team) => {
        team.players[0].static_attributes.tackle_rate = 55;
      },
    ],
    [
      'the team display name',
      (team) => {
        team.display_name = 'Arsenal FC';
      },
    ],
  ])('returns false when only %s changes', (_label, mutate) => {
    const saved = makeTeam();
    const draft = cloneTeam(saved);
    mutate(draft);

    expect(hasCodeChanged(saved, draft)).toBe(false);
  });
});

describe.each(CHECK_STATES)('session transitions from %s', (checkState) => {
  it('markPositionsEdited sets dirty while preserving the check state', () => {
    const state = makeState(checkState);
    const original = cloneTeam(state.draftTeam);

    const result = markPositionsEdited(state);

    expect(result.isDirty).toBe(true);
    expect(result.checkState).toBe(checkState);
    expect(result.draftTeam).toEqual(original);
    expect(result.savedTeam).toBe(state.savedTeam);
    expect(state.isDirty).toBe(false);
  });

  it('markCodeEdited sets dirty and stale regardless of prior state', () => {
    const state = makeState(checkState);

    const result = markCodeEdited(state);

    expect(result.isDirty).toBe(true);
    expect(result.checkState).toBe('stale');
    expect(result.draftTeam).toEqual(state.draftTeam);
    expect(result.savedTeam).toBe(state.savedTeam);
    expect(state.isDirty).toBe(false);
    expect(state.checkState).toBe(checkState);
  });

  it.each<[string, CheckTeamResult, CheckButtonState]>([
    ['clean result', checkResult(), 'ok'],
    [
      'warnings-only result',
      checkResult([], [diagnostic('warning')]),
      'ok',
    ],
    ['error result', checkResult([diagnostic('error')]), 'error'],
  ])(
    'applyCheckResult stores %s diagnostics and sets %s',
    (_label, result, expectedState) => {
      const state = makeState(checkState);

      const next = applyCheckResult(state, result);

      expect(next.checkState).toBe(expectedState);
      expect(next.diagnostics).toEqual(result);
      expect(next.isDirty).toBe(state.isDirty);
      expect(next.draftTeam).toBe(state.draftTeam);
      expect(next.savedTeam).toBe(state.savedTeam);
    },
  );

  it('applyCheckFailure marks the check stale so it can be retried', () => {
    const state = makeState(checkState);

    const next = applyCheckFailure(state);

    expect(next.checkState).toBe('stale');
    expect(next.isDirty).toBe(state.isDirty);
    expect(next.draftTeam).toBe(state.draftTeam);
    expect(next.savedTeam).toBe(state.savedTeam);
  });

  it('applySaveSuccess snapshots the draft and preserves the check state', () => {
    const state = makeState(checkState);
    state.draftTeam.players[0].play_positions.basic = 'A1';
    state.draftTeam.players[0].handlers.i_have_ball = 'decision: saved';
    state.isDirty = true;

    const next = applySaveSuccess(state);

    expect(next.savedTeam).toEqual(state.draftTeam);
    expect(next.savedTeam).not.toBe(state.draftTeam);
    expect(next.savedTeam.players[0]).not.toBe(state.draftTeam.players[0]);
    expect(next.savedTeam.players[0].handlers).not.toBe(
      state.draftTeam.players[0].handlers,
    );
    expect(next.isDirty).toBe(false);
    expect(next.checkState).toBe(checkState);
    expect(next.draftTeam).toEqual(state.draftTeam);

    next.savedTeam.players[0].play_positions.basic = 'Z40';
    expect(state.draftTeam.players[0].play_positions.basic).toBe('A1');
  });

  it('applyRevert restores positions without requesting a recheck when code is unchanged', () => {
    const state = makeState(checkState);
    state.draftTeam.players[0].play_positions.basic = 'A1';
    state.draftTeam.players[0].set_piece_positions['kick off own'] = 'B2';
    state.isDirty = true;

    const result = applyRevert(state);

    expect(result.shouldRecheck).toBe(false);
    expect(result.state.isDirty).toBe(false);
    expect(result.state.checkState).toBe(checkState);
    expect(result.state.draftTeam).toEqual(state.savedTeam);
    expect(result.state.draftTeam).not.toBe(state.savedTeam);
    expect(result.state.draftTeam.players[0]).not.toBe(
      state.savedTeam.players[0],
    );
    expect(result.state.draftTeam.players[0].play_positions.basic).toBe('K1');
    expect(
      result.state.draftTeam.players[0].set_piece_positions['kick off own'],
    ).toBe('on_ball');
  });

  it.each<[string, (team: TeamDetails) => void]>([
    [
      'preamble',
      (team) => {
        team.preamble = 'let changed = true';
      },
    ],
    ...HANDLER_IDS.map<[string, (team: TeamDetails) => void]>((handlerId) => [
      handlerId,
      (team) => {
        team.players[0].handlers[handlerId] = 'decision: changed';
      },
    ]),
  ])(
    'applyRevert restores both positions and %s code and requests a recheck',
    (_label, mutateCode) => {
      const state = makeState(checkState);
      state.draftTeam.players[0].play_positions.basic = 'A1';
      state.draftTeam.players[1].handlers.i_have_ball = 'decision: draft';
      mutateCode(state.draftTeam);
      state.isDirty = true;

      const result = applyRevert(state);

      expect(result.shouldRecheck).toBe(true);
      expect(result.state.isDirty).toBe(false);
      expect(result.state.checkState).toBe(checkState);
      expect(result.state.draftTeam).toEqual(state.savedTeam);
      expect(result.state.draftTeam.players[0].play_positions.basic).toBe('K1');
      expect(result.state.draftTeam.players[1].handlers.i_have_ball).toBe(
        'decision: pass_to teammate 7',
      );
    },
  );
});

describe('getErrorPlayerNumbers', () => {
  function handlerError(
    player: number,
    handlerId: HandlerId = 'i_have_ball',
  ): CheckDiagnostic {
    return {
      location: { scope: 'handler', player, handler: handlerId },
      severity: 'error',
      line: 1,
      col: 1,
      message: `error for player ${player}`,
    };
  }

  function handlerWarning(player: number): CheckDiagnostic {
    return {
      location: { scope: 'handler', player, handler: 'ball_is_free' },
      severity: 'warning',
      line: 2,
      col: 1,
      message: `warning for player ${player}`,
    };
  }

  it('returns an empty set for null diagnostics', () => {
    expect([...getErrorPlayerNumbers(null)]).toEqual([]);
  });

  it('includes only handler errors from the errors list', () => {
    const result = checkResult(
      [
        diagnostic('error'),
        handlerError(3, 'i_have_ball'),
        handlerError(7, 'opponent_has_set_piece'),
        handlerError(3, 'ball_is_free'),
      ],
      [handlerWarning(5)],
    );

    expect([...getErrorPlayerNumbers(result)].sort((a, b) => a - b)).toEqual([
      3, 7,
    ]);
  });

  it.each<[string, CheckTeamResult]>([
    ['clean result', checkResult()],
    ['warnings only', checkResult([], [handlerWarning(4)])],
    ['preamble error only', checkResult([diagnostic('error')])],
  ])('returns an empty set for %s', (_label, result) => {
    expect([...getErrorPlayerNumbers(result)]).toEqual([]);
  });
});

describe('applySkillsSaved', () => {
  it('updates static attributes in both saved and draft teams while preserving session state and draft edits', () => {
    const state = makeState('stale');
    state.isDirty = true;
    state.diagnostics = checkResult([diagnostic('error')]);
    state.draftTeam.players[0].play_positions.basic = 'A1';
    state.draftTeam.players[0].handlers.i_have_ball = 'decision: draft';
    state.draftTeam.preamble = 'let draft = true';
    const original = cloneTeam(state.savedTeam);
    const updatedAttributes = {
      reaction_rate: 100,
      speed_rate: 90,
      tackle_rate: 80,
      shot_power: 70,
      shot_accuracy: 60,
    };

    const next = applySkillsSaved(state, [
      { number: 9, static_attributes: updatedAttributes },
    ]);

    for (const team of [next.savedTeam, next.draftTeam]) {
      const player = team.players.find((candidate) => candidate.number === 9)!;
      expect(player.static_attributes).toEqual(updatedAttributes);
      expect(player.name).toBe('Striker');
      expect(player.play_positions).toEqual({ basic: 'B20', defence: 'A18' });
      expect(player.set_piece_positions).toEqual({
        'kick off opp': 'C15',
      });
      expect(player.handlers.i_have_ball).toBe('decision: pass_to teammate 7');
      expect(
        team.players.find((candidate) => candidate.number === 1)!
          .static_attributes,
      ).toEqual(original.players[0].static_attributes);
    }

    expect(next.isDirty).toBe(true);
    expect(next.checkState).toBe('stale');
    expect(next.diagnostics).toEqual(state.diagnostics);
    expect(next.savedTeam.preamble).toBe('let attack_speed = 2');
    expect(next.draftTeam.preamble).toBe('let draft = true');
    expect(next.draftTeam.players[0].play_positions.basic).toBe('A1');
    expect(next.draftTeam.players[0].handlers.i_have_ball).toBe(
      'decision: draft',
    );
    expect(next.savedTeam.players[0].play_positions.basic).toBe('K1');
    expect(next.savedTeam.players[0].handlers.i_have_ball).toBe(
      'decision: shoot_to_goal',
    );
    expect(state.savedTeam.players[1].static_attributes.reaction_rate).toBe(90);
    expect(next.savedTeam).not.toBe(state.savedTeam);
    expect(next.draftTeam).not.toBe(state.draftTeam);
  });

  it('keeps clean state clean and ignores updates for unknown player numbers', () => {
    const state = makeState('ok');
    const before = cloneTeam(state.draftTeam);

    const next = applySkillsSaved(state, [
      {
        number: 7,
        static_attributes: {
          reaction_rate: 100,
          speed_rate: 100,
          tackle_rate: 100,
          shot_power: 100,
          shot_accuracy: 100,
        },
      },
    ]);

    expect(next.isDirty).toBe(false);
    expect(next.checkState).toBe('ok');
    expect(next.savedTeam).toEqual(before);
    expect(next.draftTeam).toEqual(before);
  });

  it('keeps saved skills when main revert restores dirty positions and code', () => {
    const state = makeState('stale');
    state.isDirty = true;
    state.draftTeam.players[0].play_positions.basic = 'A1';
    state.draftTeam.preamble = 'let draft = true';
    const updatedAttributes = {
      reaction_rate: 100,
      speed_rate: 90,
      tackle_rate: 80,
      shot_power: 70,
      shot_accuracy: 60,
    };
    const saved = applySkillsSaved(state, [
      { number: 9, static_attributes: updatedAttributes },
    ]);

    const reverted = applyRevert(saved);

    expect(reverted.shouldRecheck).toBe(true);
    expect(reverted.state.isDirty).toBe(false);
    expect(reverted.state.draftTeam.players[0].play_positions.basic).toBe('K1');
    expect(reverted.state.draftTeam.preamble).toBe('let attack_speed = 2');
    expect(
      reverted.state.draftTeam.players.find((player) => player.number === 9)!
        .static_attributes,
    ).toEqual(updatedAttributes);
  });
});
