import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type {
  PlayerHandlers,
  PlayerSkillsUpdate,
  PlayerStaticAttributes,
  SkillBudgetRules,
  TeamDetails,
  TeamPlayer,
} from '../api/types';
import { messages } from '../i18n';
import { formatApiError } from '../i18n/errors';
import {
  SKILL_IDS,
  getMaxTeamCost,
  getPlayerSkillCost,
  getSkillStepCost,
  getSkillTeamCost,
  getTeamSkillCost,
} from '../editor/skillsModel';
import SkillsModal from './SkillsModal.svelte';

function rulesFixture(): SkillBudgetRules {
  const rows = [
    [10, 0, 0],
    [20, 1, 1],
    [30, 1, 2],
    [40, 1, 3],
    [50, 2, 5],
    [60, 2, 7],
    [70, 4, 11],
    [80, 4, 15],
    [90, 8, 23],
    [100, 8, 31],
  ] as const;
  return {
    preset_budgets: [300, 500, 750, 1000, null],
    cost_table: rows.map(([value, step_cost, cumulative_cost]) => ({
      value,
      step_cost,
      cumulative_cost,
    })),
  };
}

function makeHandlers(): PlayerHandlers {
  return {
    i_have_ball: '',
    ball_is_free: '',
    team_has_ball: '',
    opponent_has_ball: '',
    i_have_set_piece: '',
    team_has_set_piece: '',
    opponent_has_set_piece: '',
  };
}

function makePlayer(
  number: number,
  attributes: Partial<PlayerStaticAttributes> = {},
): TeamPlayer {
  return {
    number,
    name: `Player ${number}`,
    static_attributes: {
      speed_rate: 50,
      reaction_rate: 50,
      tackle_rate: 50,
      shot_power: 50,
      shot_accuracy: 50,
      ...attributes,
    },
    play_positions: {},
    set_piece_positions: {},
    handlers: makeHandlers(),
  };
}

function makeTeam(skillBudget: number | null = 500): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: skillBudget,
    preamble: '',
    players: Array.from({ length: 11 }, (_, index) => makePlayer(index + 1)),
  };
}

function modalProps(
  overrides: {
    team?: TeamDetails;
    activePlayerNumber?: number;
    rules?: SkillBudgetRules;
  } = {},
) {
  return {
    team: overrides.team ?? makeTeam(),
    activePlayerNumber: overrides.activePlayerNumber ?? 1,
    rules: overrides.rules ?? rulesFixture(),
    onsave: vi.fn(async (_players: PlayerSkillsUpdate[]) => {}),
    oncancel: vi.fn(),
  };
}

function rosterRowKey(number: number): string {
  return `player-${number}`;
}

describe('SkillsModal', () => {
  afterEach(() => {
    document.body.innerHTML = '';
  });

  it('opens pre-selected on the active player with a compact streamlined layout and step costs inside every cube', () => {
    const rules = rulesFixture();
    const team = makeTeam(500);
    const props = modalProps({
      team,
      activePlayerNumber: 9,
      rules,
    });
    const view = render(SkillsModal, props);

    expect(screen.getByTestId('skills-modal-title').textContent?.trim()).toBe(
      team.display_name,
    );

    const modePlayer = screen.getByTestId('skills-mode-by-player');
    const modeSkill = screen.getByTestId('skills-mode-by-skill');
    expect(modePlayer.textContent?.trim()).toBe(messages.editor.skills.byPlayer);
    expect(modeSkill.textContent?.trim()).toBe(messages.editor.skills.bySkill);
    expect(modePlayer.getAttribute('aria-pressed')).toBe('true');
    expect(screen.getByTestId('skills-modal-close').textContent?.trim()).toBe(
      '✕',
    );
    expect(screen.queryByTestId('skills-help-btn')).toBeNull();
    expect(screen.queryByTestId('skills-scope-badge')).toBeNull();
    expect(screen.queryByTestId('skills-team-swatch')).toBeNull();

    expect(screen.getByTestId('skills-team-budget')).toBeTruthy();
    expect(screen.queryByTestId('skills-player-budget')).toBeNull();
    const expectedSpent = getTeamSkillCost(team.players, rules);
    expect(expectedSpent).toBe(275);
    expect(
      screen.getByTestId('skills-team-budget-label').textContent?.trim(),
    ).toBe(messages.editor.skills.teamBudget);
    expect(
      screen.getByTestId('skills-team-budget-spent').textContent?.trim(),
    ).toBe(`${expectedSpent} / 500`);
    expect(
      screen.getByTestId('skills-team-budget-status').textContent?.trim(),
    ).toBe(messages.editor.skills.remaining(225));
    expect(
      Number.parseFloat(
        (screen.getByTestId('skills-team-budget-fill') as HTMLElement).style
          .width,
      ),
    ).toBeCloseTo(55, 3);
    expect(
      screen.getByTestId('skills-team-budget').getAttribute('data-over-budget'),
    ).toBe('false');

    expect(screen.queryByTestId('skills-roster-header')).toBeNull();
    expect(
      screen
        .getByTestId('skills-roster-list')
        .querySelectorAll('[data-testid^="skills-player-row-"]'),
    ).toHaveLength(11);
    expect(screen.queryAllByTestId(/role/)).toHaveLength(0);
    expect(screen.queryAllByTestId(/mini-track|mini-fill/)).toHaveLength(0);
    const player9Row = screen.getByTestId('skills-player-row-9');
    expect(player9Row.textContent).toContain('#09');
    expect(player9Row.textContent).toContain('Player 9');
    expect(player9Row.getAttribute('aria-pressed')).toBe('true');
    expect(
      screen.getByTestId('skills-player-cost-9').textContent?.trim(),
    ).toBe(
      String(
        getPlayerSkillCost(
          team.players.find((player) => player.number === 9)!.static_attributes,
          rules,
        ),
      ),
    );

    expect(screen.getByTestId('skills-detail-title').textContent?.trim()).toBe(
      messages.editor.skills.playerTitle(9, 'Player 9'),
    );
    expect(screen.queryByTestId('skills-tier-legend')).toBeNull();
    expect(screen.queryByTestId('skills-detail-desc')).toBeNull();
    expect(screen.queryByTestId('skills-hint')).toBeNull();
    expect(screen.queryAllByTestId(/description/)).toHaveLength(0);

    const rows = screen.getAllByTestId(/^skill-row-/);
    expect(rows.map((row) => row.getAttribute('data-testid'))).toEqual(
      SKILL_IDS.map((skillId) => `skill-row-${skillId}`),
    );
    for (const skillId of SKILL_IDS) {
      const row = screen.getByTestId(`skill-row-${skillId}`);
      expect(row.textContent).toContain(
        messages.editor.skills.items[skillId].name,
      );
      const cubes = within(row).getAllByTestId(/^skill-cube-/);
      expect(cubes).toHaveLength(10);
      expect(
        cubes.map((cube) => cube.textContent?.trim()),
      ).toEqual(
        rules.cost_table.map((entry) =>
          String(getSkillStepCost(rules, entry.value)),
        ),
      );
      expect(
        cubes.map((cube) => cube.classList.contains('filled')),
      ).toEqual(rules.cost_table.map((entry) => 50 >= entry.value));
      expect(
        screen.getByTestId(`skill-value-${skillId}`).textContent?.trim(),
      ).toBe('50');
    }

    const save = screen.getByTestId('skills-save-btn');
    const cancel = screen.getByTestId('skills-cancel-btn');
    expect(save.textContent?.trim()).toBe(messages.editor.skills.save);
    expect(cancel.textContent?.trim()).toBe(messages.editor.skills.cancel);
    expect(
      save.compareDocumentPosition(cancel) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(
      screen.getByTestId('skills-validation-msg').textContent?.trim(),
    ).toBe('');
    view.unmount();
  });

  it('switches between By Player and By Skill views and updates all live totals', async () => {
    const rules = rulesFixture();
    const team = makeTeam(500);
    const view = render(SkillsModal, modalProps({ team, rules }));

    const initialPlayer = team.players[0];
    await fireEvent.click(
      screen.getByTestId('skill-cube-speed_rate-100'),
    );
    const player1Cost = getPlayerSkillCost(
      { ...initialPlayer.static_attributes, speed_rate: 100 },
      rules,
    );
    expect(player1Cost).toBe(51);
    expect(
      screen.getByTestId('skills-player-cost-1').textContent?.trim(),
    ).toBe('51');
    expect(
      screen.getByTestId('skills-team-budget-spent').textContent?.trim(),
    ).toBe('301 / 500');
    expect(
      screen.getByTestId('skills-team-budget-status').textContent?.trim(),
    ).toBe(messages.editor.skills.remaining(199));

    await fireEvent.click(screen.getByTestId('skills-player-row-2'));
    expect(screen.getByTestId('skills-detail-title').textContent?.trim()).toBe(
      messages.editor.skills.playerTitle(2, 'Player 2'),
    );
    await fireEvent.click(screen.getByTestId('skills-player-row-1'));

    await fireEvent.click(screen.getByTestId('skills-mode-by-skill'));
    expect(
      screen.getByTestId('skills-mode-by-skill').getAttribute('aria-pressed'),
    ).toBe('true');
    expect(screen.getByTestId('skills-detail-title').textContent?.trim()).toBe(
      messages.editor.skills.items.speed_rate.name,
    );
    expect(screen.getByTestId('skills-skill-row-speed_rate')).toBeTruthy();
    expect(
      screen
        .getByTestId('skills-roster-list')
        .querySelectorAll('[data-testid^="skills-skill-row-"]'),
    ).toHaveLength(SKILL_IDS.length);

    const playersWithSpeed100 = team.players.map((player) =>
      player.number === 1
        ? { ...player, static_attributes: { ...player.static_attributes, speed_rate: 100 } }
        : player,
    );
    expect(
      screen.getByTestId('skills-skill-cost-speed_rate').textContent?.trim(),
    ).toBe(String(getSkillTeamCost(playersWithSpeed100, 'speed_rate', rules)));
    expect(
      screen.getByTestId('skills-skill-cost-speed_rate').textContent?.trim(),
    ).toBe('81');

    const bySkillRows = screen.getAllByTestId(/^skill-row-/);
    expect(bySkillRows).toHaveLength(11);
    expect(
      bySkillRows.map((row) => row.getAttribute('data-testid')),
    ).toEqual(
      team.players.map(
        (player) => `skill-row-${rosterRowKey(player.number)}`,
      ),
    );
    expect(
      screen.getByTestId(`skill-value-${rosterRowKey(1)}`).textContent?.trim(),
    ).toBe('100');
    expect(
      screen.getByTestId(`skill-value-${rosterRowKey(2)}`).textContent?.trim(),
    ).toBe('50');
    expect(
      screen
        .getByTestId(`skill-cube-${rosterRowKey(1)}-100`)
        .classList.contains('filled'),
    ).toBe(true);
    expect(
      screen
        .getByTestId(`skill-cube-${rosterRowKey(2)}-100`)
        .classList.contains('filled'),
    ).toBe(false);

    await fireEvent.click(
      screen.getByTestId(`skill-cube-${rosterRowKey(2)}-80`),
    );
    expect(
      screen.getByTestId(`skill-value-${rosterRowKey(2)}`).textContent?.trim(),
    ).toBe('80');
    expect(
      screen.getByTestId('skills-skill-cost-speed_rate').textContent?.trim(),
    ).toBe('91');
    expect(
      screen.getByTestId('skills-team-budget-spent').textContent?.trim(),
    ).toBe('311 / 500');

    const player2Updated = team.players[1];
    await fireEvent.click(screen.getByTestId('skills-mode-by-player'));
    expect(
      screen.getByTestId('skills-player-cost-2').textContent?.trim(),
    ).toBe(
      String(
        getPlayerSkillCost(
          { ...player2Updated.static_attributes, speed_rate: 80 },
          rules,
        ),
      ),
    );
    expect(
      screen.getByTestId('skills-player-cost-2').textContent?.trim(),
    ).toBe('35');
    expect(
      screen
        .getByTestId('skill-cube-speed_rate-80')
        .classList.contains('filled'),
    ).toBe(true);
    view.unmount();
  });

  it('allows temporary soft-cap overflow, shows the exact overflow, and re-enables Save once back within budget', async () => {
    const rules = rulesFixture();
    const team = makeTeam(300);
    const view = render(SkillsModal, modalProps({ team, rules }));

    const save = screen.getByTestId('skills-save-btn') as HTMLButtonElement;
    expect(save.disabled).toBe(false);

    await fireEvent.click(screen.getByTestId('skill-cube-speed_rate-100'));

    expect(
      screen.getByTestId('skills-team-budget-spent').textContent?.trim(),
    ).toBe('301 / 300');
    expect(
      screen.getByTestId('skills-team-budget-status').textContent?.trim(),
    ).toBe(messages.editor.skills.overBudget(1));
    expect(
      screen.getByTestId('skills-team-budget').getAttribute('data-over-budget'),
    ).toBe('true');
    expect(
      screen.getByTestId('skills-validation-msg').textContent?.trim(),
    ).toBe(messages.editor.skills.overBudget(1));
    expect(save.disabled).toBe(true);

    await fireEvent.click(screen.getByTestId('skill-cube-speed_rate-50'));

    expect(
      screen.getByTestId('skills-team-budget-spent').textContent?.trim(),
    ).toBe('275 / 300');
    expect(
      screen.getByTestId('skills-team-budget-status').textContent?.trim(),
    ).toBe(messages.editor.skills.remaining(25));
    expect(
      screen.getByTestId('skills-team-budget').getAttribute('data-over-budget'),
    ).toBe('false');
    expect(
      screen.getByTestId('skills-validation-msg').textContent?.trim(),
    ).toBe('');
    expect(save.disabled).toBe(false);
    view.unmount();
  });

  it.each([
    [500, false, false],
    [300, true, false],
    [275, true, false],
    [270, false, true],
    [null, false, false],
  ])(
    'marks the team budget as warn only when capped, not over, and at least 90 percent filled (budget %s)',
    async (budget, expectedWarn, expectedOver) => {
      const rules = rulesFixture();
      const team = makeTeam(budget);
      const view = render(SkillsModal, modalProps({ team, rules }));
      const fill = screen.getByTestId('skills-team-budget-fill');
      const overflow = (
        screen.getByTestId('skills-team-budget').getAttribute('data-over-budget')
      ) === 'true';

      expect(fill.classList.contains('is-warn')).toBe(expectedWarn);
      expect(fill.classList.contains('is-over')).toBe(expectedOver);
      expect(overflow).toBe(expectedOver);
      if (budget !== null) {
        expect(
          screen
            .getByTestId('skills-team-budget-status')
            .classList.contains('is-warn'),
        ).toBe(expectedWarn);
      }
      view.unmount();
    },
  );

  it('shows the unlimited label and progress against the theoretical maximum while keeping Save enabled', async () => {
    const rules = rulesFixture();
    const team = makeTeam(null);
    const view = render(SkillsModal, modalProps({ team, rules }));
    const maxTotal = getMaxTeamCost(team.players.length, rules);
    expect(maxTotal).toBe(1705);

    expect(
      screen.getByTestId('skills-team-budget-label').textContent?.trim(),
    ).toBe(messages.editor.skills.unlimited);
    expect(
      screen.getByTestId('skills-team-budget-spent').textContent?.trim(),
    ).toBe(`275 / ${maxTotal}`);
    expect(
      Number.parseFloat(
        (screen.getByTestId('skills-team-budget-fill') as HTMLElement).style
          .width,
      ),
    ).toBeCloseTo((275 / maxTotal) * 100, 3);
    expect(
      screen.getByTestId('skills-team-budget').getAttribute('data-over-budget'),
    ).toBe('false');
    const save = screen.getByTestId('skills-save-btn') as HTMLButtonElement;
    expect(save.disabled).toBe(false);

    for (const player of team.players) {
      await fireEvent.click(
        screen.getByTestId(`skills-player-row-${player.number}`),
      );
      for (const skillId of SKILL_IDS) {
        await fireEvent.click(screen.getByTestId(`skill-cube-${skillId}-100`));
      }
    }

    expect(
      screen.getByTestId('skills-team-budget-spent').textContent?.trim(),
    ).toBe(`${maxTotal} / ${maxTotal}`);
    expect(
      Number.parseFloat(
        (screen.getByTestId('skills-team-budget-fill') as HTMLElement).style
          .width,
      ),
    ).toBeCloseTo(100, 3);
    expect(
      screen.getByTestId('skills-team-budget').getAttribute('data-over-budget'),
    ).toBe('false');
    expect(save.disabled).toBe(false);
    view.unmount();
  });

  it('submits all draft skills on save and closes save failures by retaining the draft and showing a localized error', async () => {
    const rules = rulesFixture();
    const team = makeTeam(500);
    const successProps = modalProps({ team, rules });
    const successView = render(SkillsModal, successProps);
    await fireEvent.click(screen.getByTestId('skill-cube-speed_rate-100'));
    await fireEvent.click(screen.getByTestId('skills-save-btn'));
    await waitFor(() => {
      expect(successProps.onsave).toHaveBeenCalledTimes(1);
    });
    const savedUpdates = successProps.onsave.mock.calls[0][0];
    expect(savedUpdates).toHaveLength(11);
    expect(savedUpdates.map((update) => update.number)).toEqual(
      Array.from({ length: 11 }, (_, index) => index + 1),
    );
    expect(savedUpdates[0].static_attributes.speed_rate).toBe(100);
    expect(savedUpdates[1].static_attributes.speed_rate).toBe(50);
    expect(successProps.oncancel).not.toHaveBeenCalled();
    successView.unmount();

    const error = { code: 'STORAGE_ERROR', message: 'disk full' };
    const failureProps = modalProps({ team, rules });
    failureProps.onsave.mockRejectedValue(error);
    const failureView = render(SkillsModal, failureProps);
    await fireEvent.click(screen.getByTestId('skill-cube-speed_rate-100'));
    await fireEvent.click(screen.getByTestId('skills-save-btn'));
    await waitFor(() => {
      expect(
        screen.getByTestId('skills-validation-msg').textContent?.trim(),
      ).toBe(
        formatApiError(error, messages.editor.skills.saveErrors),
      );
    });
    expect(screen.getByTestId('skills-modal')).toBeTruthy();
    expect(
      screen.getByTestId('skill-value-speed_rate').textContent?.trim(),
    ).toBe('100');
    expect(
      (screen.getByTestId('skills-save-btn') as HTMLButtonElement).disabled,
    ).toBe(false);
    failureView.unmount();
  });

  it('disables Save, Cancel, close, Escape, and backdrop while saving is in flight', async () => {
    let resolveSave!: () => void;
    const pendingSave = new Promise<void>((resolve) => {
      resolveSave = resolve;
    });
    const props = modalProps();
    props.onsave.mockReturnValue(pendingSave);
    const view = render(SkillsModal, props);

    await fireEvent.click(screen.getByTestId('skills-save-btn'));

    const save = screen.getByTestId('skills-save-btn') as HTMLButtonElement;
    const cancel = screen.getByTestId('skills-cancel-btn') as HTMLButtonElement;
    const close = screen.getByTestId('skills-modal-close') as HTMLButtonElement;
    expect(save.disabled).toBe(true);
    expect(cancel.disabled).toBe(true);
    expect(close.disabled).toBe(true);
    await fireEvent.keyDown(window, { key: 'Escape' });
    await fireEvent.click(screen.getByTestId('skills-modal-backdrop'));
    expect(props.oncancel).not.toHaveBeenCalled();

    resolveSave();
    await waitFor(() => {
      expect(save.disabled).toBe(false);
    });
    expect(props.onsave).toHaveBeenCalledTimes(1);
    expect(props.oncancel).not.toHaveBeenCalled();
    view.unmount();
  });

  it.each([
    [
      'cancel button',
      (props: ReturnType<typeof modalProps>) => {
        fireEvent.click(screen.getByTestId('skills-cancel-btn'));
        return props;
      },
    ],
    [
      'close button',
      (props: ReturnType<typeof modalProps>) => {
        fireEvent.click(screen.getByTestId('skills-modal-close'));
        return props;
      },
    ],
    [
      'Escape key',
      (props: ReturnType<typeof modalProps>) => {
        fireEvent.keyDown(window, { key: 'Escape' });
        return props;
      },
    ],
    [
      'backdrop click',
      (props: ReturnType<typeof modalProps>) => {
        fireEvent.click(screen.getByTestId('skills-modal-backdrop'));
        return props;
      },
    ],
  ])('cancels via %s without saving', async (_label, cancelAction) => {
    const props = modalProps();
    const view = render(SkillsModal, props);
    await fireEvent.click(screen.getByTestId('skill-cube-speed_rate-100'));

    await cancelAction(props);

    expect(props.oncancel).toHaveBeenCalledTimes(1);
    expect(props.onsave).not.toHaveBeenCalled();
    view.unmount();
  });

  it('does not cancel when clicking inside the modal dialog', async () => {
    const props = modalProps();
    const view = render(SkillsModal, props);

    await fireEvent.click(screen.getByTestId('skills-modal'));
    expect(props.oncancel).not.toHaveBeenCalled();
    view.unmount();
  });
});
