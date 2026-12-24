import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { PlayerHandlers, TeamDetails, TeamPlayer } from '../api/types';
import { messages } from '../i18n';
import {
  SKILL_IDS,
  buildSkillSegments,
  getSkillColor,
  type SkillId,
} from '../editor/skillsModel';
import SkillsInspectorPane from './SkillsInspectorPane.svelte';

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

function makePlayer(number: number, values: Record<SkillId, number>): TeamPlayer {
  return {
    number,
    name: `Player ${number}`,
    static_attributes: {
      reaction_rate: values.reaction_rate,
      speed_rate: values.speed_rate,
      tackle_rate: values.tackle_rate,
      shot_power: values.shot_power,
      shot_accuracy: values.shot_accuracy,
    },
    play_positions: {},
    set_piece_positions: {},
    handlers: makeHandlers(),
  };
}

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    preamble: '',
    players: [
      makePlayer(1, {
        speed_rate: 50,
        reaction_rate: 80,
        tackle_rate: 40,
        shot_power: 30,
        shot_accuracy: 20,
      }),
      makePlayer(9, {
        speed_rate: 90,
        reaction_rate: 100,
        tackle_rate: 10,
        shot_power: 85,
        shot_accuracy: 60,
      }),
      makePlayer(10, {
        speed_rate: 55,
        reaction_rate: 19,
        tackle_rate: 99,
        shot_power: 0,
        shot_accuracy: 100,
      }),
      makePlayer(11, {
        speed_rate: 10,
        reaction_rate: 20,
        tackle_rate: 30,
        shot_power: 70,
        shot_accuracy: 50,
      }),
    ],
  };
}

function styleValue(element: Element, property: string): string {
  const value = (element as HTMLElement).style.getPropertyValue(property).trim();
  return value || element.getAttribute('style')?.trim() || '';
}

describe('SkillsInspectorPane', () => {
  afterEach(() => {
    document.body.innerHTML = '';
  });

  it.each([
    [1, '#01', 50],
    [9, '#09', 90],
    [10, '#10', 55],
    [11, '#11', 10],
  ])(
    'renders a single accordion section open by default for player %i with zero-padded title %s',
    async (selectedPlayerNumber, expectedNumber, speedRate) => {
      const team = makeTeam();
      const onEdit = vi.fn();
      const view = render(SkillsInspectorPane, {
        team,
        selectedPlayerNumber,
        onEdit,
      });

      const section = screen.getByTestId('inspector-skills-section');
      const headers = section.querySelectorAll('button[aria-expanded]');
      expect(headers).toHaveLength(1);
      const header = headers[0] as HTMLButtonElement;
      expect(header.getAttribute('aria-expanded')).toBe('true');
      expect(header.textContent?.trim()).toContain(
        messages.editor.skills.sectionTitle(selectedPlayerNumber),
      );
      expect(header.textContent).toContain(expectedNumber);
      expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
        messages.editor.skills.sectionTitle(selectedPlayerNumber),
      );

      const rows = screen.getAllByTestId(/^inspector-skill-row-/);
      expect(rows).toHaveLength(SKILL_IDS.length);
      expect(rows.map((row) => row.getAttribute('data-testid'))).toEqual(
        SKILL_IDS.map((skillId) => `inspector-skill-row-${skillId}`),
      );

      const player = team.players.find(
        (candidate) => candidate.number === selectedPlayerNumber,
      )!;
      for (const skillId of SKILL_IDS) {
        const row = screen.getByTestId(`inspector-skill-row-${skillId}`);
        const value = player.static_attributes[skillId];
        expect(row.textContent).toContain(
          messages.editor.skills.items[skillId].name,
        );
        const bars = within(row).getAllByTestId('inspector-skill-bar');
        expect(bars).toHaveLength(10);
        const expectedSegments = buildSkillSegments(value);
        expect(
          bars.map((bar) => bar.classList.contains('filled')),
        ).toEqual(expectedSegments.map((segment) => segment.filled));
        const expectedColor = getSkillColor(value);
        for (const [index, bar] of bars.entries()) {
          if (expectedSegments[index].filled) {
            expect(styleValue(bar, '--bar-color')).toBe(
              expectedSegments[index].color,
            );
          }
        }
        const valueEl = screen.getByTestId(`inspector-skill-val-${skillId}`);
        expect(valueEl.textContent?.trim()).toBe(String(value));
        expect(styleValue(valueEl, '--bar-val-color')).toBe(expectedColor);
      }

      expect(
        within(section).getByTestId('inspector-skill-row-speed_rate')
          .querySelectorAll('[data-testid="inspector-skill-bar"].filled').length,
      ).toBe(buildSkillSegments(speedRate).filter((segment) => segment.filled).length);

      expect(screen.getAllByTestId('inspector-skills-section')).toHaveLength(1);
      expect(section.parentElement?.querySelectorAll('[aria-expanded]')).toHaveLength(
        1,
      );
      const editButton = within(section).getByTestId('inspector-edit-skills');
      expect(within(section).getAllByRole('button')).toEqual([
        header,
        editButton,
      ]);
      expect(editButton.textContent?.trim()).toBe(messages.editor.skills.edit);
      expect(
        screen
          .getByTestId('inspector-skills-list')
          .compareDocumentPosition(editButton) &
          Node.DOCUMENT_POSITION_FOLLOWING,
      ).toBeTruthy();
      expect(editButton.closest('[data-testid="inspector-skills-section"]')).toBe(
        section,
      );
      expect(section.querySelectorAll('textarea, input, select')).toHaveLength(0);
      await fireEvent.click(editButton);
      expect(onEdit).toHaveBeenCalledTimes(1);
      view.unmount();
    },
  );

  it('updates title and skill values immediately when selectedPlayerNumber changes and handles unknown players', async () => {
    const team = makeTeam();
    const view = render(SkillsInspectorPane, {
      team,
      selectedPlayerNumber: 1,
    });

    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(1),
    );
    expect(
      screen.getByTestId('inspector-skill-val-speed_rate').textContent?.trim(),
    ).toBe('50');
    expect(
      screen.getByTestId('inspector-skill-val-reaction_rate').textContent?.trim(),
    ).toBe('80');

    await view.rerender({ team, selectedPlayerNumber: 9 });

    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(9),
    );
    for (const skillId of SKILL_IDS) {
      const expected = team.players.find((player) => player.number === 9)!
        .static_attributes[skillId];
      expect(
        screen.getByTestId(`inspector-skill-val-${skillId}`).textContent?.trim(),
      ).toBe(String(expected));
      const filled = within(
        screen.getByTestId(`inspector-skill-row-${skillId}`),
      )
        .getAllByTestId('inspector-skill-bar')
        .filter((bar) => bar.classList.contains('filled')).length;
      expect(filled).toBe(
        buildSkillSegments(expected).filter((segment) => segment.filled).length,
      );
    }

    await view.rerender({ team, selectedPlayerNumber: 7 });
    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(7),
    );
    expect(screen.queryAllByTestId(/^inspector-skill-row-/)).toHaveLength(0);
    expect(screen.queryByTestId('inspector-edit-skills')).toBeNull();
    view.unmount();
  });

  it('collapses and re-expands skill rows via the accordion header and keeps collapsed state when switching players', async () => {
    const team = makeTeam();
    const view = render(SkillsInspectorPane, {
      team,
      selectedPlayerNumber: 1,
    });

    const header = screen.getByTestId('inspector-skills-header');
    expect(header.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getAllByTestId(/^inspector-skill-row-/)).toHaveLength(
      SKILL_IDS.length,
    );

    await fireEvent.click(header);
    expect(header.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryAllByTestId(/^inspector-skill-row-/)).toHaveLength(0);
    expect(screen.queryByTestId('inspector-edit-skills')).toBeNull();
    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(1),
    );

    await view.rerender({ team, selectedPlayerNumber: 9 });
    expect(header.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryAllByTestId(/^inspector-skill-row-/)).toHaveLength(0);
    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(9),
    );

    await fireEvent.click(header);
    expect(header.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getAllByTestId(/^inspector-skill-row-/)).toHaveLength(
      SKILL_IDS.length,
    );
    expect(screen.getByTestId('inspector-edit-skills')).toBeTruthy();
    expect(
      screen.getByTestId('inspector-skill-val-speed_rate').textContent?.trim(),
    ).toBe('90');
    view.unmount();
  });
});
