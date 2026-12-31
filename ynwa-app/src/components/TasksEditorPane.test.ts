import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type {
  HandlerId,
  PlayerTasks,
  Task,
  TaskGroup,
  TaskTemplate,
  TeamDetails,
} from '../api/types';
import { messages } from '../i18n';
import TasksEditorPane from './TasksEditorPane.svelte';

const labels = messages.editor.tasks;

function template(
  id: string,
  group: TaskTemplate['group'],
  description: string,
  code: string,
): TaskTemplate {
  return { id, name: `Template ${id}`, group, description, code };
}

function templatesFixture(): TaskTemplate[] {
  return [
    template(
      'press',
      'play',
      'Если ты среди {let press_count = 3} ближайших - отбирай мяч. Всего {press_count}.',
      'if is_among_closest_to_ball(count = press_count) then\n    decision: chase_ball\nend if\ndecision: run_to attack_position',
    ),
    template('run', 'play', 'Беги в атаку.', 'decision: run_to attack_position'),
    template('pass', 'play', 'Пасуй.', 'decision: pass_to teammate 9'),
    template('hold', 'play', 'Держи позицию.', 'decision: stop'),
    template('kick', 'setpiece', 'Розыгрыш.', 'decision: default_set_piece_kick'),
    template('taker', 'setpiece', 'Бей.', 'decision: shoot_to_goal'),
    template('shape', 'setpiece', 'Форма.', 'decision: run_to basic_position'),
  ];
}

function codeTask(code = 'decision: stop'): Task {
  return { kind: 'code', code };
}

function tasksFixture(playerNumber: number): PlayerTasks {
  if (playerNumber === 1) {
    return {
      i_have_ball: {
        kind: 'template',
        template_id: 'press',
        params: {},
      },
      ball_is_free: codeTask('decision: chase_ball\nsecond line'),
      team_has_ball: { kind: 'template', template_id: 'run', params: {} },
      opponent_has_ball: { kind: 'template', template_id: 'pass', params: {} },
      i_have_set_piece: { kind: 'template', template_id: 'kick', params: {} },
      team_has_set_piece: { kind: 'template', template_id: 'taker', params: {} },
      opponent_has_set_piece: {
        kind: 'template',
        template_id: 'shape',
        params: {},
      },
    };
  }
  return {
    i_have_ball: { kind: 'template', template_id: 'ghost', params: {} },
    ball_is_free: codeTask('decision: stop'),
    team_has_ball: codeTask('decision: stop'),
    opponent_has_ball: codeTask('decision: stop'),
    i_have_set_piece: { kind: 'template', template_id: 'kick', params: {} },
    team_has_set_piece: { kind: 'template', template_id: 'taker', params: {} },
    opponent_has_set_piece: {
      kind: 'template',
      template_id: 'shape',
      params: {},
    },
  };
}

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    players: [1, 9].map((number) => ({
      number,
      name: `Player ${number}`,
      static_attributes: {
        reaction_rate: 50,
        speed_rate: 50,
        tackle_rate: 50,
        shot_power: 50,
        shot_accuracy: 50,
      },
      play_positions: {},
      set_piece_positions: {},
      tasks: tasksFixture(number),
    })),
  };
}

interface PaneProps {
  team: TeamDetails;
  selectedPlayerNumber: number;
  templates: readonly TaskTemplate[];
  onTaskChange: (
    playerNumber: number,
    handlerId: HandlerId,
    task: Task,
  ) => void;
  onOpenTaskPicker: (
    playerNumber: number,
    handlerId: HandlerId,
    group: TaskGroup,
    currentTask: Task,
  ) => void;
  registerFlush?: (flush: () => void) => void;
  onCreateTemplate: () => void;
  onEditTemplate: (template: TaskTemplate) => void;
}

function paneProps(
  overrides: {
    team?: TeamDetails;
    selectedPlayerNumber?: number;
    templates?: readonly TaskTemplate[];
    onTaskChange?: PaneProps['onTaskChange'];
    onOpenTaskPicker?: PaneProps['onOpenTaskPicker'];
    registerFlush?: (flush: () => void) => void;
    onCreateTemplate?: () => void;
    onEditTemplate?: (template: TaskTemplate) => void;
  } = {},
): PaneProps {
  const onTaskChange = vi.fn();
  const onOpenTaskPicker = vi.fn();
  const onCreateTemplate = vi.fn();
  const onEditTemplate = vi.fn();
  return {
    team: overrides.team ?? makeTeam(),
    selectedPlayerNumber: overrides.selectedPlayerNumber ?? 1,
    templates: overrides.templates ?? templatesFixture(),
    onTaskChange: overrides.onTaskChange ?? onTaskChange,
    onOpenTaskPicker: overrides.onOpenTaskPicker ?? onOpenTaskPicker,
    registerFlush: overrides.registerFlush,
    onCreateTemplate: overrides.onCreateTemplate ?? onCreateTemplate,
    onEditTemplate: overrides.onEditTemplate ?? onEditTemplate,
  };
}

describe('TasksEditorPane', () => {
  afterEach(() => {
    document.body.innerHTML = '';
  });

  it.each([1, 9])(
    'renders player-scoped play and set-piece tab titles and the templates tab without a #NN pill for player %i',
    async (playerNumber) => {
      const view = render(TasksEditorPane, paneProps({ selectedPlayerNumber: playerNumber }));
      const tabbar = screen.getByTestId('tasks-tabbar');

      expect(tabbar.querySelectorAll('[role="tab"]')).toHaveLength(3);
      expect(screen.getByTestId('tasks-tab-play').textContent?.trim()).toBe(
        labels.playTabTitle(playerNumber),
      );
      expect(screen.getByTestId('tasks-tab-setpiece').textContent?.trim()).toBe(
        labels.setpieceTabTitle(playerNumber),
      );
      expect(screen.getByTestId('tasks-tab-templates').textContent?.trim()).toBe(
        labels.templatesTabTitle,
      );
      expect(tabbar.textContent).not.toContain('#');
      expect(screen.queryByTestId('code-player-pill')).toBeNull();
      view.unmount();
    },
  );

  it('lists 4 play cards and 3 set-piece cards with open accordions by default', async () => {
    const view = render(TasksEditorPane, paneProps());
    const playHandlers: HandlerId[] = [
      'i_have_ball',
      'ball_is_free',
      'team_has_ball',
      'opponent_has_ball',
    ];
    const setPieceHandlers: HandlerId[] = [
      'i_have_set_piece',
      'team_has_set_piece',
      'opponent_has_set_piece',
    ];

    expect(screen.getAllByTestId(/^task-card-[a-z_]+$/)).toHaveLength(4);
    for (const handlerId of playHandlers) {
      expect(screen.getByTestId(`task-card-${handlerId}`)).toBeTruthy();
      expect(
        screen
          .getByTestId(`task-card-header-${handlerId}`)
          .getAttribute('aria-expanded'),
      ).toBe('true');
      expect(screen.getByTestId(`task-card-body-${handlerId}`)).toBeTruthy();
    }
    for (const handlerId of setPieceHandlers) {
      expect(screen.queryByTestId(`task-card-${handlerId}`)).toBeNull();
    }

    await fireEvent.click(screen.getByTestId('tasks-tab-setpiece'));
    expect(screen.getAllByTestId(/^task-card-[a-z_]+$/)).toHaveLength(3);
    for (const handlerId of setPieceHandlers) {
      expect(screen.getByTestId(`task-card-${handlerId}`)).toBeTruthy();
    }
    for (const handlerId of playHandlers) {
      expect(screen.queryByTestId(`task-card-${handlerId}`)).toBeNull();
    }
    view.unmount();
  });

  it('switching players updates tab titles, cards, and missing-template fallback', async () => {
    const props = paneProps({ selectedPlayerNumber: 1 });
    const view = render(TasksEditorPane, props);

    await view.rerender({ ...props, selectedPlayerNumber: 9 });
    expect(screen.getByTestId('tasks-tab-play').textContent?.trim()).toBe(
      labels.playTabTitle(9),
    );
    expect(
      screen.getByTestId('task-missing-template-i_have_ball').textContent?.trim(),
    ).toBe(labels.missingTemplate('ghost'));
    expect(
      screen.getByTestId('task-card-preview-i_have_ball').textContent?.trim(),
    ).toBe(labels.missingTemplate('ghost'));
    view.unmount();
  });

  it('toggles situation accordions and shows previews for template and inline tasks', async () => {
    const view = render(TasksEditorPane, paneProps());
    const header = screen.getByTestId('task-card-header-i_have_ball');
    expect(
      screen.getByTestId('task-card-preview-ball_is_free').textContent?.trim(),
    ).toBe(`${labels.codePrefix} decision: chase_ball`);
    expect(
      screen.getByTestId('task-card-preview-i_have_ball').textContent,
    ).not.toBe('');
    expect(screen.getByTestId('task-card-preview-team_has_ball').textContent?.trim()).toBe(
      'Template run',
    );

    await fireEvent.click(header);
    expect(header.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('task-card-body-i_have_ball')).toBeNull();
    expect(screen.getByTestId('task-card-preview-i_have_ball').textContent?.trim()).toBe(
      'Template press',
    );

    await fireEvent.click(header);
    expect(screen.getByTestId('task-card-body-i_have_ball')).toBeTruthy();
    view.unmount();
  });

  it('edits only parameter values inline, updates refs live, and commits on blur without debounce', async () => {
    const onTaskChange = vi.fn();
    const view = render(
      TasksEditorPane,
      paneProps({ onTaskChange, templates: templatesFixture() }),
    );
    const input = screen.getByTestId(
      'task-param-input-i_have_ball-press_count',
    ) as HTMLInputElement;
    const ref = screen.getByTestId('task-param-ref-i_have_ball-press_count');

    expect(input.value).toBe('3');
    expect(input.style.width).toBe('4ch');
    expect(input.getAttribute('aria-label')).toBe('press_count');
    expect(ref.textContent?.trim()).toBe('3');
    expect(screen.getByTestId('task-description-i_have_ball').textContent).not.toContain(
      'let press_count =',
    );

    await fireEvent.input(input, { target: { value: '7' } });
    expect(input.value).toBe('7');
    expect(ref.textContent?.trim()).toBe('7');
    expect(onTaskChange).not.toHaveBeenCalled();

    await fireEvent.blur(input);
    expect(onTaskChange).toHaveBeenCalledTimes(1);
    expect(onTaskChange).toHaveBeenCalledWith(1, 'i_have_ball', {
      kind: 'template',
      template_id: 'press',
      params: { press_count: '7' },
    });
    view.unmount();
  });

  it('does not commit on blur when the parameter value is unchanged', async () => {
    const onTaskChange = vi.fn();
    const view = render(TasksEditorPane, paneProps({ onTaskChange }));
    const input = screen.getByTestId(
      'task-param-input-i_have_ball-press_count',
    ) as HTMLInputElement;

    await fireEvent.focus(input);
    await fireEvent.input(input, { target: { value: '3' } });
    await fireEvent.blur(input);
    expect(onTaskChange).not.toHaveBeenCalled();
    view.unmount();
  });

  it('commits a focused-but-unblurred parameter edit through the registered flush callback', async () => {
    let flush: (() => void) | undefined;
    const onTaskChange = vi.fn();
    const view = render(
      TasksEditorPane,
      paneProps({
        onTaskChange,
        registerFlush: (callback) => {
          flush = callback;
        },
      }),
    );
    const input = screen.getByTestId(
      'task-param-input-i_have_ball-press_count',
    ) as HTMLInputElement;
    await fireEvent.input(input, { target: { value: '9' } });
    expect(onTaskChange).not.toHaveBeenCalled();
    expect(flush).toBeDefined();

    flush!();
    expect(onTaskChange).toHaveBeenCalledTimes(1);
    expect(onTaskChange.mock.calls[0][2]).toEqual({
      kind: 'template',
      template_id: 'press',
      params: { press_count: '9' },
    });
    flush!();
    expect(onTaskChange).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('renders multiline template descriptions as readable lines with inline inputs', async () => {
    const multilineTemplate = template(
      'multiline',
      'play',
      '\nЕсли мяч ближе {let catch_distance = 10} метров - лови.\nСмещайся в {let left_zone = region M1:M2}, если мяч на левой половине поля.\n',
      'decision: stop',
    );
    const team = makeTeam();
    team.players[0].tasks.i_have_ball = {
      kind: 'template',
      template_id: 'multiline',
      params: {},
    };
    const view = render(
      TasksEditorPane,
      paneProps({ team, templates: [multilineTemplate] }),
    );

    const description = screen.getByTestId('task-description-i_have_ball');
    expect(description.querySelectorAll('.task-description-line')).toHaveLength(2);
    const firstLine = screen.getByTestId('task-description-line-i_have_ball-0');
    const secondLine = screen.getByTestId('task-description-line-i_have_ball-1');
    expect(firstLine.textContent).toContain('Если мяч ближе');
    expect(
      firstLine.contains(
        screen.getByTestId('task-param-input-i_have_ball-catch_distance'),
      ),
    ).toBe(true);
    expect(firstLine.textContent).toContain('метров - лови.');
    expect(secondLine.textContent).toContain('Смещайся в');
    expect(
      secondLine.contains(
        screen.getByTestId('task-param-input-i_have_ball-left_zone'),
      ),
    ).toBe(true);
    expect(
      screen.getByTestId('task-param-input-i_have_ball-left_zone').style.width,
    ).toBe(`${'region M1:M2'.length + 1}ch`);
    expect(secondLine.textContent).toContain(
      ', если мяч на левой половине поля.',
    );
    expect(
      firstLine.contains(
        screen.getByTestId('task-param-input-i_have_ball-left_zone'),
      ),
    ).toBe(false);
    view.unmount();
  });

  it('renders inline code in a read-only highlighted preview', async () => {
    const view = render(TasksEditorPane, paneProps());
    await tick();
    const preview = screen.getByTestId('task-code-preview-ball_is_free');
    expect(preview.querySelector('.cm-lineNumbers')).not.toBeNull();
    expect(
      Array.from(preview.querySelectorAll('.cm-line')).map((line) => line.textContent),
    ).toEqual(['decision: chase_ball', 'second line']);
    const content = preview.querySelector<HTMLElement>('.cm-content');
    expect(content?.getAttribute('contenteditable')).toBe('false');
    view.unmount();
  });

  it('requests the task picker with player, handler, group, and current task', async () => {
    const onOpenTaskPicker = vi.fn();
    const view = render(TasksEditorPane, paneProps({ onOpenTaskPicker }));
    const task = makeTeam().players[0].tasks.team_has_ball;

    await fireEvent.click(screen.getByTestId('task-change-btn-team_has_ball'));
    expect(onOpenTaskPicker).toHaveBeenCalledWith(
      1,
      'team_has_ball',
      'play',
      task,
    );

    await fireEvent.click(screen.getByTestId('tasks-tab-setpiece'));
    await fireEvent.click(screen.getByTestId('task-change-btn-i_have_set_piece'));
    expect(onOpenTaskPicker).toHaveBeenLastCalledWith(
      1,
      'i_have_set_piece',
      'setpiece',
      makeTeam().players[0].tasks.i_have_set_piece,
    );
    view.unmount();
  });

  it('renders an empty pane defensively when the selected player is missing', async () => {
    const view = render(TasksEditorPane, paneProps({ selectedPlayerNumber: 7 }));
    expect(screen.getByTestId('tasks-tab-play').textContent?.trim()).toBe(
      labels.playTabTitle(7),
    );
    expect(screen.queryAllByTestId(/^task-card-/)).toHaveLength(0);
    view.unmount();
  });
  it('renders the templates tab with count, alphabetical rows, badges, usage counts, and actions', async () => {
    const onCreateTemplate = vi.fn();
    const onEditTemplate = vi.fn();
    const view = render(
      TasksEditorPane,
      paneProps({ onCreateTemplate, onEditTemplate }),
    );

    await fireEvent.click(screen.getByTestId('tasks-tab-templates'));
    expect(screen.getByTestId('templates-pane')).toBeTruthy();
    expect(screen.queryAllByTestId(/^task-card-/)).toHaveLength(0);
    expect(screen.getByTestId('templates-count').textContent?.trim()).toBe(
      labels.templatesCount(7),
    );
    expect(screen.getByTestId('templates-create-btn').textContent?.trim()).toBe(
      labels.createTemplate,
    );

    const list = screen.getByTestId('templates-list');
    const rowIds = Array.from(list.children).map((child) =>
      child.getAttribute('data-testid'),
    );
    expect(rowIds).toEqual([
      'template-row-hold',
      'template-row-kick',
      'template-row-pass',
      'template-row-press',
      'template-row-run',
      'template-row-shape',
      'template-row-taker',
    ]);

    expect(
      screen.getByTestId('template-group-badge-press').textContent?.trim(),
    ).toBe(labels.templateGroupPlay);
    expect(
      screen.getByTestId('template-group-badge-kick').textContent?.trim(),
    ).toBe(labels.templateGroupSetPiece);
    expect(
      screen.getByTestId('template-name-press').textContent?.trim(),
    ).toBe('Template press');

    expect(
      screen.getByTestId('template-usage-kick').textContent?.trim(),
    ).toBe(labels.templateUsageCount(2));
    expect(
      screen.getByTestId('template-usage-press').textContent?.trim(),
    ).toBe(labels.templateUsageCount(1));
    expect(screen.queryByTestId('template-usage-hold')).toBeNull();

    for (const id of ['hold', 'kick', 'pass', 'press', 'run', 'shape', 'taker']) {
      const row = screen.getByTestId(`template-row-${id}`);
      expect(within(row).getAllByRole('button')).toHaveLength(2);
    }
    expect(screen.queryByTestId(/delete/)).toBeNull();

    await fireEvent.click(screen.getByTestId('templates-create-btn'));
    expect(onCreateTemplate).toHaveBeenCalledTimes(1);

    const kickTemplate = templatesFixture().find((item) => item.id === 'kick')!;
    await fireEvent.click(screen.getByTestId('template-edit-btn-kick'));
    expect(onEditTemplate).toHaveBeenCalledWith(kickTemplate);
    expect(screen.queryByTestId('template-description-kick')).toBeNull();
    view.unmount();
  });

  it('expands and collapses formatted template descriptions with parameter and reference pills', async () => {
    const templates = [
      template(
        'parametric',
        'play',
        'Press within {let press_count = 3} nearest and {press_count}.',
        'decision: stop',
      ),
      template('empty', 'setpiece', '', 'decision: stop'),
    ];
    const view = render(TasksEditorPane, paneProps({ templates }));

    await fireEvent.click(screen.getByTestId('tasks-tab-templates'));
    const header = screen.getByTestId('template-row-header-parametric');
    expect(header.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('template-description-parametric')).toBeNull();

    await fireEvent.click(header);
    expect(header.getAttribute('aria-expanded')).toBe('true');
    const description = screen.getByTestId('template-description-parametric');
    expect(
      within(description).getByTestId(
        'template-description-param-parametric-press_count',
      ).textContent?.trim(),
    ).toBe('press_count = 3');
    expect(
      within(description).getByTestId(
        'template-description-ref-parametric-press_count',
      ).textContent?.trim(),
    ).toBe('press_count');
    expect(description.textContent).toContain('Press within');

    await fireEvent.click(header);
    expect(header.getAttribute('aria-expanded')).toBe('false');
    expect(screen.queryByTestId('template-description-parametric')).toBeNull();

    await fireEvent.click(screen.getByTestId('template-row-header-empty'));
    expect(
      screen.getByTestId('template-description-empty-empty').textContent?.trim(),
    ).toBe(labels.emptyPreview);
    view.unmount();
  });
  it('renders the edit action inside the same row header container as the toggle button', async () => {
    const view = render(TasksEditorPane, paneProps());
    await fireEvent.click(screen.getByTestId('tasks-tab-templates'));

    for (const id of ['hold', 'kick', 'pass', 'press', 'run', 'shape', 'taker']) {
      const head = screen.getByTestId(`template-row-head-${id}`);
      expect(within(head).getByTestId(`template-row-header-${id}`)).toBeTruthy();
      expect(within(head).getByTestId(`template-edit-btn-${id}`)).toBeTruthy();
      expect(screen.getByTestId(`template-row-${id}`).firstElementChild).toBe(head);
    }
    view.unmount();
  });
});

// Keep waitFor imported for async tick flushes in future tests.
void waitFor;
