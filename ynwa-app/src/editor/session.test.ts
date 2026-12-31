import { describe, expect, it } from 'vitest';
import type { TeamDetails } from '../api/types';
import { cloneTeam } from './session';

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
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
        tasks: {
          i_have_ball: {
            kind: 'template',
            template_id: 'press_or_attack',
            params: { press_count: '5' },
          },
          ball_is_free: { kind: 'code', code: 'decision: stop' },
          team_has_ball: { kind: 'code', code: 'decision: stop' },
          opponent_has_ball: { kind: 'code', code: 'decision: stop' },
          i_have_set_piece: { kind: 'code', code: 'decision: stop' },
          team_has_set_piece: { kind: 'code', code: 'decision: stop' },
          opponent_has_set_piece: { kind: 'code', code: 'decision: stop' },
        },
      },
    ],
  };
}

describe('cloneTeam', () => {
  it('deeply isolates players, positions, attributes, and tasks from the source', () => {
    const original = makeTeam();
    const clone = cloneTeam(original);

    expect(clone).toEqual(original);
    expect(clone).not.toBe(original);
    expect(clone.players).not.toBe(original.players);
    expect(clone.players[0]).not.toBe(original.players[0]);
    expect(clone.players[0].tasks).not.toBe(original.players[0].tasks);
    expect(clone.players[0].tasks.i_have_ball).not.toBe(
      original.players[0].tasks.i_have_ball,
    );
    const clonedTask = clone.players[0].tasks.i_have_ball;
    expect(clonedTask.kind).toBe('template');
    if (clonedTask.kind === 'template') {
      expect(clonedTask.params).not.toBe(
        original.players[0].tasks.i_have_ball.kind === 'template'
          ? original.players[0].tasks.i_have_ball.params
          : undefined,
      );
    }
    expect(clone.players[0].static_attributes).not.toBe(
      original.players[0].static_attributes,
    );
    expect(clone.players[0].play_positions).not.toBe(
      original.players[0].play_positions,
    );
    expect(clone.players[0].set_piece_positions).not.toBe(
      original.players[0].set_piece_positions,
    );

    clone.players[0].name = 'Changed';
    clone.players[0].play_positions.basic = 'Z40';
    clone.players[0].set_piece_positions['kick off own'] = 'A1';
    clone.players[0].static_attributes.speed_rate = 99;
    if (clonedTask.kind === 'template') {
      clonedTask.params.press_count = '9';
    }
    clone.players[0].tasks.ball_is_free = {
      kind: 'code',
      code: 'decision: changed',
    };

    expect(original.players[0].name).toBe('Keeper');
    expect(original.players[0].play_positions.basic).toBe('K1');
    expect(original.players[0].set_piece_positions['kick off own']).toBe(
      'on_ball',
    );
    expect(original.players[0].static_attributes.speed_rate).toBe(50);
    expect(
      original.players[0].tasks.i_have_ball.kind === 'template'
        ? original.players[0].tasks.i_have_ball.params.press_count
        : undefined,
    ).toBe('5');
    expect(original.players[0].tasks.ball_is_free).toEqual({
      kind: 'code',
      code: 'decision: stop',
    });
  });
});
