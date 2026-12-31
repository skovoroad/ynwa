import { fireEvent, render, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type {
  PlayerStaticAttributes,
  PlayerTasks,
  SkillBudgetRules,
  TeamDetails,
  TeamPlayer,
} from '../api/types';
import { messages } from '../i18n';
import {
  SKILL_IDS,
  SKILL_LEVEL_COLORS,
  SKILL_TIERS,
  getMaxTeamCost,
  getSkillColor,
  getSkillStepCost,
  type SkillId,
} from '../editor/skillsModel';
import SkillsInspectorPane from './SkillsInspectorPane.svelte';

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

function makeTasks(): PlayerTasks {
  const code = { kind: 'code' as const, code: 'decision: stop' };
  return {
    i_have_ball: code,
    ball_is_free: code,
    team_has_ball: code,
    opponent_has_ball: code,
    i_have_set_piece: code,
    team_has_set_piece: code,
    opponent_has_set_piece: code,
  };
}

function makePlayer(
  number: number,
  values: Partial<PlayerStaticAttributes> = {},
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
      ...values,
    },
    play_positions: {},
    set_piece_positions: {},
    tasks: makeTasks(),
  };
}

function makeTeam(
  players: TeamPlayer[],
  skillBudget: number | null = 500,
): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: skillBudget,
    players,
  };
}

function defaultTeam(skillBudget: number | null = 500): TeamDetails {
  return makeTeam(
    [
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
        shot_power: 80,
        shot_accuracy: 60,
      }),
    ],
    skillBudget,
  );
}

function paneProps(
  overrides: {
    team?: TeamDetails;
    selectedPlayerNumber?: number;
    rules?: SkillBudgetRules;
  } = {},
) {
  return {
    team: overrides.team ?? defaultTeam(),
    selectedPlayerNumber: overrides.selectedPlayerNumber ?? 1,
    rules: overrides.rules ?? rulesFixture(),
    onSkillChange: vi.fn(),
  };
}

function styleValue(element: Element, property: string): string {
  const value = (element as HTMLElement).style.getPropertyValue(property).trim();
  return value || element.getAttribute('style')?.trim() || '';
}

function fillWidth(element: Element): number {
  const raw = (element as HTMLElement).style.width;
  expect(raw).not.toContain('NaN');
  return Number.parseFloat(raw);
}

describe('SkillsInspectorPane', () => {
  afterEach(() => {
    document.body.innerHTML = '';
  });

  it.each([
    [1, '#01'],
    [9, '#09'],
  ])(
    'renders a single open accordion with the compact team budget bar and 5 two-row skill rows for player %i',
    async (selectedPlayerNumber, expectedNumber) => {
      const team = defaultTeam();
      const rules = rulesFixture();
      const props = paneProps({ team, selectedPlayerNumber, rules });
      const view = render(SkillsInspectorPane, props);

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

      const budget = screen.getByTestId('inspector-team-budget');
      expect(budget.closest('[data-testid="inspector-skills-section"]')).toBe(
        section,
      );
      expect(budget.getAttributeNames().sort()).toEqual(['class', 'data-testid']);

      const rows = screen.getAllByTestId(/^inspector-skill-row-/);
      expect(rows).toHaveLength(SKILL_IDS.length);
      expect(rows.map((row) => row.getAttribute('data-testid'))).toEqual(
        SKILL_IDS.map((skillId) => `inspector-skill-row-${skillId}`),
      );

      const player = team.players.find(
        (candidate) => candidate.number === selectedPlayerNumber,
      )!;
      const expectedStepCosts = SKILL_TIERS.map((tier) =>
        String(getSkillStepCost(rules, tier)),
      );
      expect(
        [...new Set(expectedStepCosts.map(Number))].sort((a, b) => a - b),
      ).toEqual([0, 1, 2, 4, 8]);

      for (const skillId of SKILL_IDS) {
        const row = screen.getByTestId(`inspector-skill-row-${skillId}`);
        const value = player.static_attributes[skillId];
        const head = within(row).getByTestId(`inspector-skill-head-${skillId}`);
        expect(head.textContent).toContain(
          messages.editor.skills.items[skillId].name,
        );
        const valueEl = within(head).getByTestId(
          `inspector-skill-val-${skillId}`,
        );
        expect(valueEl.textContent?.trim()).toBe(String(value));
        expect(styleValue(valueEl, '--bar-val-color')).toBe(
          getSkillColor(value),
        );

        const cubeContainer = within(row).getByTestId(
          `inspector-skill-cubes-${skillId}`,
        );
        const cubes = within(cubeContainer).getAllByRole('button');
        expect(cubes).toHaveLength(10);
        expect(cubes.map((cube) => cube.textContent?.trim())).toEqual(
          expectedStepCosts,
        );
        expect(
          cubes.map((cube) => cube.classList.contains('filled')),
        ).toEqual(SKILL_TIERS.map((tier) => value >= tier));
        for (const [index, cube] of cubes.entries()) {
          expect(cube.getAttribute('data-testid')).toBe(
            `inspector-skill-cube-${skillId}-${SKILL_TIERS[index]}`,
          );
          expect(styleValue(cube, '--cube-color')).toBe(
            SKILL_LEVEL_COLORS[index],
          );
        }
      }

      expect(screen.getAllByTestId('inspector-skills-section')).toHaveLength(1);
      expect(
        within(section).getAllByRole('button').map((button) => button.getAttribute('data-testid')),
      ).toEqual([
        'inspector-skills-header',
        ...SKILL_IDS.flatMap((skillId) =>
          SKILL_TIERS.map((tier) => `inspector-skill-cube-${skillId}-${tier}`),
        ),
      ]);
      expect(section.querySelectorAll('textarea, input, select')).toHaveLength(0);
      view.unmount();
    },
  );

  it.each(SKILL_IDS)(
    'raising, lowering, and re-clicking %s cubes invokes onSkillChange with the selected tier',
    async (skillId) => {
      const rules = rulesFixture();
      let team = makeTeam([makePlayer(1)]);
      const props = paneProps({ team, rules, selectedPlayerNumber: 1 });
      const view = render(SkillsInspectorPane, props);

      await fireEvent.click(
        screen.getByTestId(`inspector-skill-cube-${skillId}-100`),
      );

      team = makeTeam([
        makePlayer(1, {
          [skillId]: 100,
        } as Partial<PlayerStaticAttributes>),
      ]);
      await view.rerender({ ...props, team });
      expect(
        screen
          .getByTestId(`inspector-skill-cube-${skillId}-100`)
          .classList.contains('filled'),
      ).toBe(true);

      await fireEvent.click(
        screen.getByTestId(`inspector-skill-cube-${skillId}-30`),
      );

      team = makeTeam([
        makePlayer(1, {
          [skillId]: 30,
        } as Partial<PlayerStaticAttributes>),
      ]);
      await view.rerender({ ...props, team });
      expect(
        screen
          .getByTestId(`inspector-skill-cube-${skillId}-40`)
          .classList.contains('filled'),
      ).toBe(false);

      await fireEvent.click(
        screen.getByTestId(`inspector-skill-cube-${skillId}-30`),
      );

      expect(props.onSkillChange.mock.calls).toEqual([
        [1, skillId as SkillId, 100],
        [1, skillId as SkillId, 30],
        [1, skillId as SkillId, 30],
      ]);
      view.unmount();
    },
  );

  it('updates skill cubes when switching players while preserving the full-team budget total', async () => {
    const team = defaultTeam();
    const rules = rulesFixture();
    const props = paneProps({ team, rules, selectedPlayerNumber: 1 });
    const view = render(SkillsInspectorPane, props);

    const initialSpent = screen
      .getByTestId('inspector-team-budget-spent')
      .textContent?.trim();
    expect(initialSpent).toBe('102 / 500');
    expect(
      screen
        .getByTestId('inspector-skill-val-speed_rate')
        .textContent?.trim(),
    ).toBe('50');

    await view.rerender({ ...props, selectedPlayerNumber: 9 });

    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(9),
    );
    expect(
      screen
        .getByTestId('inspector-team-budget-spent')
        .textContent?.trim(),
    ).toBe(initialSpent);
    expect(
      screen
        .getByTestId('inspector-skill-val-speed_rate')
        .textContent?.trim(),
    ).toBe('90');
    expect(
      screen
        .getByTestId('inspector-skill-cube-reaction_rate-100')
        .classList.contains('filled'),
    ).toBe(true);
    expect(
      screen
        .getByTestId('inspector-skill-cube-reaction_rate-90')
        .classList.contains('filled'),
    ).toBe(true);
    expect(
      screen
        .getByTestId('inspector-skill-val-shot_power')
        .textContent?.trim(),
    ).toBe('80');
    view.unmount();
  });

  it('collapses and re-expands the budget bar and skill rows while keeping the header title', async () => {
    const view = render(SkillsInspectorPane, paneProps());

    const header = screen.getByTestId('inspector-skills-header');
    expect(header.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-team-budget')).toBeTruthy();
    expect(screen.getAllByTestId(/^inspector-skill-row-/)).toHaveLength(
      SKILL_IDS.length,
    );

    await fireEvent.click(header);
    expect(header.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('inspector-team-budget')).toBeNull();
    expect(screen.queryAllByTestId(/^inspector-skill-row-/)).toHaveLength(0);
    expect(screen.queryAllByTestId(/^inspector-skill-cube-/)).toHaveLength(0);
    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(1),
    );

    await fireEvent.click(header);
    expect(header.getAttribute('aria-expanded')).toBe('true');
    expect(screen.getByTestId('inspector-team-budget')).toBeTruthy();
    expect(screen.getAllByTestId(/^inspector-skill-row-/)).toHaveLength(
      SKILL_IDS.length,
    );
    expect(
      screen
        .getByTestId('inspector-skill-val-speed_rate')
        .textContent?.trim(),
    ).toBe('50');
    view.unmount();
  });

  it('handles a selected player number missing from the roster defensively', () => {
    const view = render(
      SkillsInspectorPane,
      paneProps({ team: defaultTeam(), selectedPlayerNumber: 7 }),
    );

    expect(screen.getByTestId('inspector-skills-title').textContent?.trim()).toBe(
      messages.editor.skills.sectionTitle(7),
    );
    expect(screen.queryAllByTestId(/^inspector-skill-row-/)).toHaveLength(0);
    expect(screen.queryAllByTestId(/^inspector-skill-cube-/)).toHaveLength(0);
    expect(screen.getByTestId('inspector-team-budget')).toBeTruthy();
    view.unmount();
  });

  function renderPane(team: TeamDetails, selectedPlayerNumber = 1) {
    return render(
      SkillsInspectorPane,
      paneProps({ team, rules: rulesFixture(), selectedPlayerNumber }),
    );
  }

  const budgetCases: Array<{
    label: string;
    limit: number | null;
    players: TeamPlayer[];
    spent: number;
    maxTotal?: number;
    warnBudget: boolean;
    fillPercent: number;
    status: string | null;
  }> = [
    {
      label: 'spent / limit below 0.9',
      limit: 100,
      players: [makePlayer(1), makePlayer(2)],
      spent: 50,
      warnBudget: false,
      fillPercent: 50,
      status: messages.editor.skills.remaining(50),
    },
    {
      label: 'spent / limit exactly 0.9',
      limit: 100,
      players: [
        makePlayer(1, {
          speed_rate: 100,
          reaction_rate: 100,
          tackle_rate: 80,
          shot_power: 70,
          shot_accuracy: 30,
        }),
      ],
      spent: 90,
      warnBudget: true,
      fillPercent: 90,
      status: messages.editor.skills.remaining(10),
    },
    {
      label: 'spent equals limit',
      limit: 90,
      players: [
        makePlayer(1, {
          speed_rate: 100,
          reaction_rate: 100,
          tackle_rate: 80,
          shot_power: 70,
          shot_accuracy: 30,
        }),
      ],
      spent: 90,
      warnBudget: true,
      fillPercent: 100,
      status: messages.editor.skills.remaining(0),
    },
    {
      label: 'unlimited team',
      limit: null,
      players: Array.from({ length: 11 }, (_, index) => makePlayer(index + 1)),
      spent: 275,
      maxTotal: 1705,
      warnBudget: false,
      fillPercent: (275 / 1705) * 100,
      status: null,
    },
  ];

  it.each(budgetCases)(
    'renders the compact budget bar with exact boundaries for $label',
    (budgetCase) => {
      const rules = rulesFixture();
      const team = makeTeam(budgetCase.players, budgetCase.limit);
      const view = renderPane(team);

      expect(
        screen.getByTestId('inspector-team-budget').getAttributeNames().sort(),
      ).toEqual(['class', 'data-testid']);

      const label = screen.getByTestId('inspector-team-budget-label');
      expect(label.textContent?.trim()).toBe(
        budgetCase.limit === null
          ? messages.editor.skills.unlimited
          : messages.editor.skills.teamBudget,
      );

      const expectedMax =
        budgetCase.limit ?? budgetCase.maxTotal ?? getMaxTeamCost(11, rules);
      if (budgetCase.limit === null) {
        expect(expectedMax).toBe(1705);
      }
      expect(
        screen.getByTestId('inspector-team-budget-spent').textContent?.trim(),
      ).toBe(`${budgetCase.spent} / ${expectedMax}`);

      const fill = screen.getByTestId('inspector-team-budget-fill');
      expect(Array.from(fill.classList).sort()).toEqual(
        budgetCase.warnBudget
          ? ['budget-fill', 'is-warn']
          : ['budget-fill'],
      );
      expect(fillWidth(fill)).toBeCloseTo(budgetCase.fillPercent, 3);

      if (budgetCase.status === null) {
        expect(screen.queryByTestId('inspector-team-budget-status')).toBeNull();
      } else {
        const status = screen.getByTestId('inspector-team-budget-status');
        expect(status.textContent?.trim()).toBe(budgetCase.status);
        expect(status.classList.contains('is-warn')).toBe(
          budgetCase.warnBudget,
        );
      }
      view.unmount();
    },
  );

  it.each<[string, number, number[], number[]]>([
    [
      'only affordable cubes remain enabled',
      26,
      SKILL_TIERS.slice(0, 5) as unknown as number[],
      [60, 70, 80, 90, 100],
    ],
    [
      'reductions and the current tier remain enabled at the exact cap',
      25,
      [10, 20, 30, 40, 50],
      [60, 70, 80, 90, 100],
    ],
  ])(
    'hard-caps skill cubes: %s',
    async (_label, limit, enabledTiers, disabledTiers) => {
      const team = makeTeam([makePlayer(1)], limit);
      const props = paneProps({ team, rules: rulesFixture(), selectedPlayerNumber: 1 });
      const view = render(SkillsInspectorPane, props);

      for (const tier of enabledTiers) {
        const cube = screen.getByTestId(
          `inspector-skill-cube-speed_rate-${tier}`,
        ) as HTMLButtonElement;
        expect(cube.disabled, `tier ${tier} should be enabled`).toBe(false);
      }
      for (const tier of disabledTiers) {
        const cube = screen.getByTestId(
          `inspector-skill-cube-speed_rate-${tier}`,
        ) as HTMLButtonElement;
        expect(cube.disabled, `tier ${tier} should be disabled`).toBe(true);
        await fireEvent.click(cube);
      }
      expect(props.onSkillChange).not.toHaveBeenCalled();

      const affordable = screen.getByTestId(
        `inspector-skill-cube-speed_rate-${enabledTiers[enabledTiers.length - 1]}`,
      );
      await fireEvent.click(affordable);
      expect(props.onSkillChange).toHaveBeenCalledTimes(1);
      expect(props.onSkillChange).toHaveBeenCalledWith(
        1,
        'speed_rate',
        enabledTiers[enabledTiers.length - 1],
      );
      view.unmount();
    },
  );

  it('keeps every cube enabled for unlimited teams', async () => {
    const props = paneProps({
      team: makeTeam([makePlayer(1)], null),
      rules: rulesFixture(),
      selectedPlayerNumber: 1,
    });
    const view = render(SkillsInspectorPane, props);
    for (const skillId of SKILL_IDS) {
      for (const tier of SKILL_TIERS) {
        const cube = screen.getByTestId(
          `inspector-skill-cube-${skillId}-${tier}`,
        ) as HTMLButtonElement;
        expect(cube.disabled).toBe(false);
      }
    }
    await fireEvent.click(
      screen.getByTestId('inspector-skill-cube-shot_power-100'),
    );
    expect(props.onSkillChange).toHaveBeenCalledWith(1, 'shot_power', 100);
    view.unmount();
  });

  it('renders only the plain budget and skill row state containers', () => {
    const team = defaultTeam(500);
    const view = renderPane(team);
    const section = screen.getByTestId('inspector-skills-section');
    const budget = screen.getByTestId('inspector-team-budget');
    expect(budget.getAttributeNames().sort()).toEqual(['class', 'data-testid']);
    expect(budget.getAttribute('class')).toBe('inspector-team-budget');
    expect(section.querySelectorAll('.is-warn')).toHaveLength(0);
    view.unmount();
  });
});
