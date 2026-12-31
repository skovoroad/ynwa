import { expect, test, type Page } from '@playwright/test';
import { messages } from '../src/i18n';
import type {
  CheckTaskCodeResult,
  SaveTemplateRequest,
  TeamDetails,
} from '../src/api/types';
import {
  DEFAULT_TEMPLATES,
  createMockTeamDetails,
  getCheckTaskCodeCalls,
  getCheckTemplateCalls,
  getSaveTeamCalls,
  getSaveTemplateCalls,
  isSaveTeamPending,
  isSaveTemplatePending,
  mockTauriTeams,
  releaseSaveTeam,
  releaseSaveTemplate,
  type MockTeam,
} from './tauri-mock';

const teams: MockTeam[] = [
  { team_id: 'arsenal', display_name: 'Arsenal' },
  { team_id: 'chelsea', display_name: 'Chelsea' },
];

const taskLabels = messages.editor.tasks;
const pickerLabels = messages.editor.taskPicker;
const templateModalLabels = messages.editor.templateModal;

const errorCheckResult: CheckTaskCodeResult = {
  errors: [
    {
      severity: 'error',
      line: 2,
      col: 5,
      message: 'error at 2:5: boom',
    },
  ],
  warnings: [],
};

const warningCheckResult: CheckTaskCodeResult = {
  errors: [],
  warnings: [
    {
      severity: 'warning',
      line: 1,
      col: 1,
      message: 'warning at 1:1: unused',
    },
  ],
};

async function openEditor(page: Page, teamName = 'Arsenal') {
  await page.goto('/');
  await page.getByTestId('home-my-teams-btn').click();
  const dialog = page.getByTestId('team-select-dialog');
  await expect(dialog).toBeVisible();
  const list = dialog.getByTestId('team-select-list');
  const row = list.getByRole('button', { name: teamName });
  await expect(row).toBeVisible();
  await row.click();
  await dialog.getByTestId('team-select-confirm-btn').click();
  await expect(dialog).toHaveCount(0);
  await expect(page.getByTestId('editor-screen')).toBeVisible();
  await expect(page.getByTestId('tasks-editor-pane')).toBeVisible();
  await expect(page.getByTestId('inspector-skills-section')).toBeVisible();
}

async function expectHome(page: Page) {
  await expect(
    page.getByRole('heading', { name: 'Football::Code' }),
  ).toBeVisible();
  await expect(page.getByTestId('editor-screen')).toHaveCount(0);
}

function canvasLocator(page: Page) {
  return page.getByTestId('tactical-pitch-canvas');
}

async function waitForPitchCanvas(page: Page) {
  const canvas = page.getByTestId('tactical-pitch-canvas');
  await expect(canvas).toBeVisible();
  await expect(canvas).toHaveAttribute('data-pitch-cell', /^[0-9]+$/);
  await expect(canvas).toHaveAttribute('data-pad-left', /^[0-9]+$/);
  await expect(canvas).toHaveAttribute('data-pad-top', /^[0-9]+$/);
  return canvas;
}

async function pitchCellPoint(
  page: Page,
  cell: { c: number; r: number },
): Promise<{ x: number; y: number }> {
  const canvas = page.getByTestId('tactical-pitch-canvas');
  const box = await canvas.boundingBox();
  expect(box).not.toBeNull();
  const cellSize = Number(await canvas.getAttribute('data-pitch-cell'));
  const padLeft = Number(await canvas.getAttribute('data-pad-left'));
  const padTop = Number(await canvas.getAttribute('data-pad-top'));
  return {
    x: box!.x + padLeft + (cell.c - 0.5) * cellSize,
    y: box!.y + padTop + (40 - cell.r + 0.5) * cellSize,
  };
}

async function dragPitchMarker(
  page: Page,
  from: { c: number; r: number },
  to: { c: number; r: number },
) {
  const start = await pitchCellPoint(page, from);
  const end = await pitchCellPoint(page, to);
  await page.mouse.move(start.x, start.y);
  await page.mouse.down();
  await page.mouse.move(end.x, end.y, { steps: 6 });
  await page.mouse.up();
}

async function lastSavedTeam(page: Page): Promise<TeamDetails> {
  const calls = (await getSaveTeamCalls(page)) as Array<{
    request: { team_id: string; team: TeamDetails };
  }>;
  expect(calls.length).toBeGreaterThan(0);
  return calls[calls.length - 1].request.team;
}

async function saveCallCount(page: Page): Promise<number> {
  return (await getSaveTeamCalls(page)).length;
}

async function fillTemplateCode(page: Page, value: string) {
  const content = page
    .getByTestId('template-modal-code-editor')
    .locator('.cm-content');
  await content.click();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Backspace');
  await page.keyboard.insertText(value);
}

test('loads team and templates, renders tasks/skills panes, and switches players and tabs', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await openEditor(page);

  await expect(page.getByTestId('editor-team-name')).toHaveText('Arsenal');
  await expect(page.getByTestId('editor-toolbar').getByRole('button')).toHaveCount(1);
  await expect(page.getByTestId('editor-back-btn')).toHaveText(messages.editor.back);
  await expect(page.getByTestId('tasks-tab-play')).toHaveText(
    taskLabels.playTabTitle(1),
  );
  await expect(page.getByTestId('tasks-tab-setpiece')).toHaveText(
    taskLabels.setpieceTabTitle(1),
  );
  await expect(page.getByTestId('tasks-tab-templates')).toHaveText(
    taskLabels.templatesTabTitle,
  );
  await expect(page.getByTestId('tasks-tabbar').getByRole('tab')).toHaveCount(3);
  await expect(page.getByTestId(/^task-card-[a-z_]+$/)).toHaveCount(4);
  await expect(
    page.getByTestId('editor-right-body').locator('[data-testid^="inspector-help-"]'),
  ).toHaveCount(0);

  await page.getByTestId('tasks-tab-setpiece').click();
  await expect(page.getByTestId(/^task-card-[a-z_]+$/)).toHaveCount(3);
  await page.getByTestId('tasks-tab-play').click();
  await expect(page.getByTestId(/^task-card-[a-z_]+$/)).toHaveCount(4);

  await page.getByTestId('pitch-mode-kick_off_own').click();
  await page.getByTestId('pitch-taker-badge').click();
  await expect(page.getByTestId('tasks-tab-play')).toHaveText(
    taskLabels.playTabTitle(10),
  );
  await expect(page.getByTestId('tasks-tab-setpiece')).toHaveText(
    taskLabels.setpieceTabTitle(10),
  );
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(10),
  );
});

test('edits inline parameter values with live refs and auto-saves on blur without debounce', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await openEditor(page);

  const input = page.getByTestId('task-param-input-i_have_ball-press_count');
  const ref = page.getByTestId('task-param-ref-i_have_ball-press_count');
  await expect(input).toHaveValue('3');
  await expect(ref).toHaveText('3');
  await expect(page.getByTestId('task-description-i_have_ball')).not.toContainText(
    'let press_count =',
  );

  await input.fill('7');
  await expect(ref).toHaveText('7');
  expect(await saveCallCount(page)).toBe(0);

  await input.blur();
  await expect.poll(() => saveCallCount(page)).toBe(1);
  const saved = await lastSavedTeam(page);
  expect(saved.players[0].tasks.i_have_ball).toEqual({
    kind: 'template',
    template_id: 'press',
    params: { press_count: '7' },
  });
});

test('template picker filters, previews, preserves params on re-select, and resets on new template', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await openEditor(page);

  const input = page.getByTestId('task-param-input-i_have_ball-press_count');
  await input.fill('5');
  await input.blur();
  await expect.poll(() => saveCallCount(page)).toBe(1);

  await page.getByTestId('task-change-btn-i_have_ball').click();
  await expect(page.getByTestId('task-picker-dialog')).toBeVisible();
  await expect(page.getByTestId('task-picker-filter-play')).toHaveAttribute(
    'aria-pressed',
    'true',
  );
  await expect(page.getByTestId('task-picker-template-press')).toBeVisible();
  await expect(page.getByTestId('task-picker-template-run')).toBeVisible();
  await expect(page.getByTestId('task-picker-template-kick')).toHaveCount(0);
  await expect(page.getByTestId('task-picker-current-badge-press')).toHaveText(
    pickerLabels.currentBadge,
  );

  await page.getByTestId('task-picker-filter-setpiece').click();
  await expect(page.getByTestId('task-picker-template-press')).toBeVisible();
  await expect(page.getByTestId('task-picker-template-kick')).toBeVisible();
  await expect(page.getByTestId('task-picker-template-run')).toHaveCount(0);

  await page.getByTestId('task-picker-filter-all').click();
  await expect(page.getByTestId('task-picker-template-press')).toBeVisible();
  await expect(page.getByTestId('task-picker-template-run')).toBeVisible();
  await expect(page.getByTestId('task-picker-template-kick')).toBeVisible();

  await expect(page.getByTestId('task-picker-description-body')).toBeVisible();
  await expect(page.getByTestId('task-picker-description-body')).toContainText(
    'press_count = 3',
  );
  await expect(page.getByTestId('task-picker-code-preview')).toHaveCount(0);
  await page.getByTestId('task-picker-code-toggle').click();
  await expect(page.getByTestId('task-picker-code-preview')).toBeVisible();
  await expect(
    page.getByTestId('task-picker-preview-code-editor').locator('.cm-line').first(),
  ).toContainText('if is_among_closest_to_ball(count = press_count) then');
  const previewLayout = await page.evaluate(() => {
    const codeSection = document.querySelector(
      '[data-testid="task-picker-code-section"]',
    ) as HTMLElement;
    const editorRoot = document.querySelector(
      '[data-testid="task-picker-preview-code-editor"]',
    ) as HTMLElement;
    const cmEditor = document.querySelector(
      '[data-testid="task-picker-preview-code-editor"] .cm-editor',
    ) as HTMLElement;
    const descriptionBody = document.querySelector(
      '[data-testid="task-picker-description-body"]',
    ) as HTMLElement;
    return {
      sectionHeight: codeSection.getBoundingClientRect().height,
      editorHeight: editorRoot.getBoundingClientRect().height,
      cmHeight: cmEditor.getBoundingClientRect().height,
      descriptionColor: getComputedStyle(descriptionBody).color,
    };
  });
  expect(previewLayout.sectionHeight).toBeGreaterThan(200);
  expect(Math.abs(previewLayout.editorHeight - previewLayout.cmHeight)).toBeLessThan(1);
  expect(Math.abs(previewLayout.sectionHeight - previewLayout.editorHeight)).toBeLessThan(40);
  expect(previewLayout.descriptionColor).not.toBe('rgb(0, 0, 0)');
  await page.getByTestId('task-picker-description-toggle').click();
  await expect(page.getByTestId('task-picker-description-body')).toHaveCount(0);

  await page.getByTestId('task-picker-template-press').click();
  await page.getByTestId('task-picker-template-apply-btn').click();
  await expect(page.getByTestId('task-picker-dialog')).toHaveCount(0);
  expect(await saveCallCount(page)).toBe(1);
  await expect(input).toHaveValue('5');

  await page.getByTestId('task-change-btn-i_have_ball').click();
  await page.getByTestId('task-picker-template-run').click();
  await page.getByTestId('task-picker-template-apply-btn').click();
  await expect(page.getByTestId('task-picker-dialog')).toHaveCount(0);
  await expect.poll(() => saveCallCount(page)).toBe(2);
  await expect(page.getByTestId('task-template-name-i_have_ball')).toHaveText(
    'Run to attack',
  );
  await expect(
    page.getByTestId('task-param-input-i_have_ball-press_count'),
  ).toHaveCount(0);
  const saved = await lastSavedTeam(page);
  expect(saved.players[0].tasks.i_have_ball).toEqual({
    kind: 'template',
    template_id: 'run',
    params: {},
  });
});

test('direct code modal copies template, shows side help, blocks errors, and applies warnings', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTaskCode: [
      { result: errorCheckResult },
      { result: errorCheckResult },
      { result: warningCheckResult },
    ],
  });
  await openEditor(page);

  await page.getByTestId('task-change-btn-i_have_ball').click();
  await page.getByTestId('task-picker-tab-code').click();
  await expect(page.getByTestId('task-picker-copy-template-btn')).toHaveText(
    pickerLabels.copyTemplate,
  );
  const codeLayout = await page.evaluate(() => {
    const wrap = document.querySelector(
      '[data-testid="task-picker-code-editor-wrap"]',
    ) as HTMLElement;
    const editor = document.querySelector(
      '[data-testid="task-picker-code-editor"] .cm-editor',
    ) as HTMLElement;
    const gutters = document.querySelector(
      '[data-testid="task-picker-code-editor"] .cm-gutters',
    ) as HTMLElement;
    const templateCardBody = document.querySelector(
      '[data-testid="task-card-body-i_have_ball"]',
    ) as HTMLElement;
    const codeTab = document.querySelector(
      '[data-testid="task-picker-code-tab"]',
    ) as HTMLElement;
    const help = document.querySelector(
      '[data-testid="task-picker-help"]',
    ) as HTMLElement;
    return {
      wrapWidth: wrap.getBoundingClientRect().width,
      editorWidth: editor.getBoundingClientRect().width,
      editorBackground: getComputedStyle(editor).backgroundColor,
      guttersBackground: getComputedStyle(gutters).backgroundColor,
      templateCardBackground: getComputedStyle(templateCardBody).backgroundColor,
      codeTabBackground: getComputedStyle(codeTab).backgroundColor,
      helpBackground: getComputedStyle(help).backgroundColor,
    };
  });
  expect(Math.abs(codeLayout.editorWidth - codeLayout.wrapWidth)).toBeLessThan(1);
  expect(codeLayout.editorBackground).toBe(codeLayout.templateCardBackground);
  expect(codeLayout.guttersBackground).toBe(codeLayout.templateCardBackground);
  expect(codeLayout.codeTabBackground).toBe(codeLayout.templateCardBackground);
  expect(codeLayout.helpBackground).toBe(codeLayout.templateCardBackground);
  await page.getByTestId('task-picker-copy-template-btn').click();
  await expect(
    page.getByTestId('task-picker-code-editor').locator('.cm-line').first(),
  ).toContainText('let press_count = 3');

  const helpSectionIds = messages.editor.help.map((doc) => doc.id);
  const firstHelp = helpSectionIds[0];
  const secondHelp = helpSectionIds[1];
  await expect(
    page.getByTestId(`inspector-help-body-${firstHelp}`),
  ).toHaveCount(0);
  await page.getByTestId(`inspector-help-header-${firstHelp}`).click();
  await expect(page.getByTestId(`inspector-help-body-${firstHelp}`)).toBeVisible();
  await expect(page.getByTestId(`inspector-help-body-${secondHelp}`)).toHaveCount(0);
  await page.getByTestId(`inspector-help-header-${secondHelp}`).click();
  await expect(page.getByTestId(`inspector-help-body-${secondHelp}`)).toBeVisible();
  await page.getByTestId(`inspector-help-header-${firstHelp}`).click();
  await expect(page.getByTestId(`inspector-help-body-${firstHelp}`)).toHaveCount(0);

  await page.getByTestId('task-picker-check-btn').click();
  await expect(page.getByTestId('task-picker-diagnostics-status')).toHaveText('!');
  await expect(page.getByTestId('task-picker-diagnostic-error')).toHaveText(
    `${pickerLabels.diagnosticLine(2)}: error at 2:5: boom`,
  );
  const checkCalls = (await getCheckTaskCodeCalls(page)) as Array<{
    request: { code: string; player_number: number | null };
  }>;
  expect(checkCalls).toHaveLength(1);
  expect(checkCalls[0].request.player_number).toBe(1);
  expect(checkCalls[0].request.code).toContain('let press_count = 3');
  expect(await saveCallCount(page)).toBe(0);

  await page.getByTestId('task-picker-apply-btn').click();
  await expect.poll(async () => (await getCheckTaskCodeCalls(page)).length).toBe(2);
  await expect(page.getByTestId('task-picker-dialog')).toBeVisible();
  await expect(page.getByTestId('task-picker-diagnostic-error')).toBeVisible();
  expect(await saveCallCount(page)).toBe(0);

  await page.getByTestId('task-picker-apply-btn').click();
  await expect(page.getByTestId('task-picker-dialog')).toHaveCount(0);
  await expect.poll(() => saveCallCount(page)).toBe(1);
  const saved = await lastSavedTeam(page);
  expect(saved.players[0].tasks.i_have_ball.kind).toBe('code');
  if (saved.players[0].tasks.i_have_ball.kind === 'code') {
    expect(saved.players[0].tasks.i_have_ball.code).toContain(
      'let press_count = 3',
    );
  }
  expect((await getCheckTaskCodeCalls(page)).length).toBe(3);
});

test('pitch drag previews live and auto-saves once on release; set-piece taker swap auto-saves immediately', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await openEditor(page);
  await waitForPitchCanvas(page);

  const beforeDragCalls = await saveCallCount(page);
  await dragPitchMarker(page, { c: 2, r: 5 }, { c: 4, r: 10 });
  await expect.poll(() => saveCallCount(page)).toBe(beforeDragCalls + 1);
  const dragged = await lastSavedTeam(page);
  expect(dragged.players[0].play_positions.basic).toBe('D10');
  expect(await saveCallCount(page)).toBe(beforeDragCalls + 1);

  await page.getByTestId('pitch-mode-kick_off_own').click();
  await expect(page.getByTestId('pitch-taker-badge')).toContainText(
    messages.editor.pitch.takerBadge(10),
  );
  await page.getByTestId('pitch-assign-taker-btn').click();
  await expect.poll(() => saveCallCount(page)).toBe(beforeDragCalls + 2);
  const swapped = await lastSavedTeam(page);
  expect(
    swapped.players.find((player) => player.number === 1)!.set_piece_positions[
      'kick off own'
    ],
  ).toBe('on_ball');
  expect(
    swapped.players.find((player) => player.number === 10)!
      .set_piece_positions['kick off own'],
  ).toBe('B5');
});

test('hard-cap skills inspector disables unaffordable cubes and auto-saves an enabled click', async ({
  page,
}) => {
  const team = createMockTeamDetails('arsenal', 'Arsenal');
  team.skill_budget = 300;
  await mockTauriTeams(page, { teams, getTeam: { team } });
  await openEditor(page);

  await expect(
    page.getByTestId('inspector-skill-cube-speed_rate-100'),
  ).toBeDisabled();
  const affordable = page.getByTestId('inspector-skill-cube-speed_rate-70');
  await expect(affordable).toBeEnabled();
  await affordable.click();

  await expect.poll(() => saveCallCount(page)).toBe(1);
  const saved = await lastSavedTeam(page);
  expect(saved.players[0].static_attributes.speed_rate).toBe(70);
  await expect(
    page.getByTestId('inspector-team-budget'),
  ).toHaveAttribute('class', 'inspector-team-budget');
});

test('Back awaits active auto-save and exits only after it succeeds', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    saveTeam: [{ deferred: true }],
  });
  await openEditor(page);

  await page.getByTestId('inspector-skill-cube-speed_rate-70').click();
  await expect.poll(() => isSaveTeamPending(page, 0)).toBe(true);

  await page.getByTestId('editor-back-btn').click();
  await expect(page.getByTestId('editor-screen')).toBeVisible();
  await expect(page.getByTestId('home-my-teams-btn')).toHaveCount(0);

  await releaseSaveTeam(page, 0);
  await expectHome(page);
  expect(await saveCallCount(page)).toBe(1);
});

test('Back exits immediately when clean without confirmation', async ({ page }) => {
  await mockTauriTeams(page, { teams });
  await openEditor(page);
  await page.getByTestId('editor-back-btn').click();
  await expectHome(page);
});

test('failed auto-save shows an error modal and Back prompts exit confirmation', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    saveTeam: [
      { error: { code: 'STORAGE_ERROR', message: 'disk full' } },
    ],
  });
  await openEditor(page);

  await page.getByTestId('inspector-skill-cube-speed_rate-70').click();
  await expect(page.getByTestId('editor-error-dialog')).toBeVisible();
  await expect(page.getByTestId('editor-error-message')).toHaveText(
    messages.editor.saveErrors.STORAGE_ERROR,
  );
  await page.getByTestId('editor-error-close-btn').click();
  await expect(page.getByTestId('editor-error-dialog')).toHaveCount(0);
  await expect(page.getByTestId('editor-screen')).toBeVisible();

  await page.getByTestId('editor-back-btn').click();
  await expect(page.getByTestId('editor-exit-dialog')).toBeVisible();
  await page.getByTestId('editor-exit-cancel-btn').click();
  await expect(page.getByTestId('editor-exit-dialog')).toHaveCount(0);
  await expect(page.getByTestId('editor-screen')).toBeVisible();

  await page.getByTestId('editor-back-btn').click();
  await page.getByTestId('editor-exit-confirm-btn').click();
  await expectHome(page);
});

test('flushes a focused inline parameter edit before exiting on Back', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    saveTeam: [{ deferred: true }],
  });
  await openEditor(page);

  const input = page.getByTestId('task-param-input-i_have_ball-press_count');
  await input.fill('9');
  expect(await saveCallCount(page)).toBe(0);

  await page.getByTestId('editor-back-btn').click();
  await expect.poll(() => isSaveTeamPending(page, 0)).toBe(true);
  await expect(page.getByTestId('editor-screen')).toBeVisible();
  const saved = await lastSavedTeam(page);
  expect(saved.players[0].tasks.i_have_ball).toEqual({
    kind: 'template',
    template_id: 'press',
    params: { press_count: '9' },
  });

  await releaseSaveTeam(page, 0);
  await expectHome(page);
});

test('templates tab lists sorted templates with badges, usage counts, expandable descriptions, and actions', async ({
  page,
}) => {
  const team = createMockTeamDetails('arsenal', 'Arsenal');
  for (const player of team.players) {
    player.tasks.team_has_ball = { kind: 'code', code: 'decision: stop' };
    player.tasks.i_have_set_piece = { kind: 'code', code: 'decision: stop' };
  }
  const templates = [
    DEFAULT_TEMPLATES[2],
    DEFAULT_TEMPLATES[1],
    DEFAULT_TEMPLATES[0],
  ];
  await mockTauriTeams(page, { teams, templates, getTeam: { team } });
  await openEditor(page);

  await page.getByTestId('tasks-tab-templates').click();
  await expect(page.getByTestId('templates-pane')).toBeVisible();
  await expect(page.getByTestId('templates-count')).toHaveText(
    taskLabels.templatesCount(3),
  );
  await expect(page.getByTestId('templates-create-btn')).toHaveText(
    taskLabels.createTemplate,
  );

  const list = page.getByTestId('templates-list');
  const rows = list.locator(':scope > [data-testid^="template-row-"]');
  await expect(rows).toHaveCount(3);
  expect(
    await rows.evaluateAll((elements) =>
      elements.map((element) => element.getAttribute('data-testid')),
    ),
  ).toEqual([
    'template-row-press',
    'template-row-run',
    'template-row-kick',
  ]);
  await expect(page.getByTestId('template-group-badge-press')).toHaveText(
    taskLabels.templateGroupPlay,
  );
  await expect(page.getByTestId('template-group-badge-kick')).toHaveText(
    taskLabels.templateGroupSetPiece,
  );
  await expect(page.getByTestId('template-usage-press')).toHaveText(
    taskLabels.templateUsageCount(11),
  );
  await expect(page.getByTestId('template-usage-run')).toHaveCount(0);
  await expect(page.getByTestId('template-usage-kick')).toHaveCount(0);
  await expect(page.getByTestId('template-edit-btn-press')).toBeVisible();
  await expect(page.locator('[data-testid*="delete"]')).toHaveCount(0);
  const headerBox = await page
    .getByTestId('template-row-header-press')
    .boundingBox();
  const editBox = await page
    .getByTestId('template-edit-btn-press')
    .boundingBox();
  expect(headerBox).not.toBeNull();
  expect(editBox).not.toBeNull();
  expect(
    Math.abs(
      editBox!.y + editBox!.height / 2 - (headerBox!.y + headerBox!.height / 2),
    ),
  ).toBeLessThan(2);
  expect(editBox!.x).toBeGreaterThanOrEqual(
    headerBox!.x + headerBox!.width - 0.5,
  );

  await page.getByTestId('template-row-header-press').click();
  await expect(page.getByTestId('template-description-press')).toBeVisible();
  await expect(
    page.getByTestId('template-description-param-press-press_count'),
  ).toHaveText('press_count = 3');
  await expect(
    page.getByTestId('template-description-ref-press-press_count'),
  ).toHaveText('press_count');
  await page.getByTestId('template-row-header-press').click();
  await expect(page.getByTestId('template-description-press')).toHaveCount(0);
});

test('creates a template with inline name validation, prefix diagnostics, warnings, and appears in templates and picker', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTemplate: [
      {
        result: {
          errors: [
            {
              severity: 'error',
              line: 0,
              col: 0,
              message: 'error at 0:0: bad prefix',
            },
          ],
          warnings: [],
        },
      },
      {
        result: {
          errors: [],
          warnings: [
            {
              severity: 'warning',
              line: 1,
              col: 1,
              message: 'warning at 1:1: unused',
            },
          ],
        },
      },
    ],
  });
  await openEditor(page);
  await page.getByTestId('tasks-tab-templates').click();
  await page.getByTestId('templates-create-btn').click();
  await expect(page.getByTestId('template-modal-dialog')).toBeVisible();

  const nameInput = page.getByTestId('template-modal-name-input');
  await nameInput.fill('  press or attack  ');
  await page.getByTestId('template-modal-save-btn').click();
  await expect(page.getByTestId('template-modal-name-error')).toHaveText(
    templateModalLabels.nameErrors.duplicate,
  );
  const fieldsLayout = await page.evaluate(() => {
    const fields = document.querySelector(
      '[data-testid="template-modal-fields"]',
    ) as HTMLElement | null;
    const nameField = document.querySelector(
      '[data-testid="template-modal-name-field"]',
    ) as HTMLElement | null;
    const groupField = document.querySelector(
      '[data-testid="template-modal-group-field"]',
    ) as HTMLElement | null;
    const descriptionField = document.querySelector(
      '[data-testid="template-modal-description-field"]',
    ) as HTMLElement | null;
    const nameError = document.querySelector(
      '[data-testid="template-modal-name-error"]',
    ) as HTMLElement | null;
    if (!fields || !nameField || !groupField || !descriptionField || !nameError) {
      return null;
    }
    const fieldsRect = fields.getBoundingClientRect();
    const nameRect = nameField.getBoundingClientRect();
    const groupRect = groupField.getBoundingClientRect();
    const descriptionRect = descriptionField.getBoundingClientRect();
    return {
      errorInsideName: nameField.contains(nameError),
      nameTop: nameRect.top,
      groupTop: groupRect.top,
      nameWidth: nameRect.width,
      descriptionWidth: descriptionRect.width,
      fieldsWidth: fieldsRect.width,
    };
  });
  expect(fieldsLayout).not.toBeNull();
  expect(fieldsLayout!.errorInsideName).toBe(true);
  expect(Math.abs(fieldsLayout!.groupTop - fieldsLayout!.nameTop)).toBeLessThan(2);
  expect(
    Math.abs(fieldsLayout!.descriptionWidth - fieldsLayout!.fieldsWidth),
  ).toBeLessThan(2);
  expect(fieldsLayout!.descriptionWidth).toBeGreaterThan(
    fieldsLayout!.nameWidth * 1.5,
  );
  expect(await getCheckTemplateCalls(page)).toHaveLength(0);
  expect(await getSaveTemplateCalls(page)).toHaveLength(0);

  await nameInput.fill('');
  await page.getByTestId('template-modal-save-btn').click();
  await expect(page.getByTestId('template-modal-name-error')).toHaveText(
    templateModalLabels.nameErrors.blank,
  );
  expect(await getCheckTemplateCalls(page)).toHaveLength(0);
  expect(await getSaveTemplateCalls(page)).toHaveLength(0);

  await nameInput.fill('  New Template  ');
  await page
    .getByTestId('template-modal-description-input')
    .fill('  Broken {let x = @}  ');
  await fillTemplateCode(page, 'decision: stop');
  await page.getByTestId('template-modal-check-btn').click();
  await expect(page.getByTestId('template-modal-diagnostics')).toHaveAttribute(
    'data-open',
    'true',
  );
  await expect(
    page.getByTestId('template-modal-diagnostic-error'),
  ).toHaveText(
    `${templateModalLabels.descriptionPrefix}: error at 0:0: bad prefix`,
  );
  await expect
    .poll(async () => (await getCheckTemplateCalls(page)).length)
    .toBe(1);
  expect(await getSaveTemplateCalls(page)).toHaveLength(0);

  await page
    .getByTestId('template-modal-description-input')
    .fill('  Fixed {let x = 1}  ');
  await page.getByTestId('template-modal-check-btn').click();
  await expect(
    page.getByTestId('template-modal-diagnostic-warning'),
  ).toHaveText(
    `${templateModalLabels.diagnosticLine(1)}: warning at 1:1: unused`,
  );
  await expect
    .poll(async () => (await getCheckTemplateCalls(page)).length)
    .toBe(2);

  await page.getByTestId('template-modal-save-btn').click();
  await expect(page.getByTestId('template-modal-dialog')).toHaveCount(0);
  await expect
    .poll(async () => (await getCheckTemplateCalls(page)).length)
    .toBe(3);
  const saveCalls = (await getSaveTemplateCalls(page)) as Array<{
    request: SaveTemplateRequest;
  }>;
  expect(saveCalls).toHaveLength(1);
  expect(saveCalls[0].request).toEqual({
    id: null,
    name: 'New Template',
    group: 'play',
    description: 'Fixed {let x = 1}',
    code: 'decision: stop',
  });
  expect(await getSaveTeamCalls(page)).toHaveLength(0);

  await expect(page.getByTestId('templates-count')).toHaveText(
    taskLabels.templatesCount(4),
  );
  const list = page.getByTestId('templates-list');
  expect(
    await list
      .locator(':scope > [data-testid^="template-row-"]')
      .evaluateAll((elements) =>
        elements.map((element) => element.getAttribute('data-testid')),
      ),
  ).toEqual([
    'template-row-saved-template-1',
    'template-row-press',
    'template-row-run',
    'template-row-kick',
  ]);
  await expect(
    page.getByTestId('template-name-saved-template-1'),
  ).toHaveText('New Template');
  await expect(
    page.getByTestId('template-group-badge-saved-template-1'),
  ).toHaveText(taskLabels.templateGroupPlay);
  await page.getByTestId('template-row-header-saved-template-1').click();
  await expect(
    page.getByTestId('template-description-param-saved-template-1-x'),
  ).toHaveText('x = 1');

  await page.getByTestId('tasks-tab-play').click();
  await page.getByTestId('task-change-btn-i_have_ball').click();
  await expect(
    page.getByTestId('task-picker-template-saved-template-1'),
  ).toBeVisible();
  expect(
    await page
      .getByTestId('task-picker-template-list')
      .getByRole('button')
      .evaluateAll((elements) =>
        elements.map((element) => element.getAttribute('data-testid')),
      ),
  ).toEqual([
    'task-picker-template-saved-template-1',
    'task-picker-template-press',
    'task-picker-template-run',
  ]);
});

test('edits an existing template name, group, and description and reflects it on player cards', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await openEditor(page);
  await page.getByTestId('tasks-tab-templates').click();
  await page.getByTestId('template-edit-btn-press').click();
  await expect(page.getByTestId('template-modal-title')).toHaveText(
    templateModalLabels.editTitle,
  );
  const nameInput = page.getByTestId('template-modal-name-input');
  await expect(nameInput).toHaveValue('Press or attack');
  await expect(page.getByTestId('template-modal-group-play')).toHaveAttribute(
    'aria-pressed',
    'true',
  );

  await nameInput.fill('Edited Press');
  await page.getByTestId('template-modal-group-setpiece').click();
  await page
    .getByTestId('template-modal-description-input')
    .fill('Edited description {let press_count = 5}');
  await page.getByTestId('template-modal-save-btn').click();
  await expect(page.getByTestId('template-modal-dialog')).toHaveCount(0);
  expect(await getSaveTeamCalls(page)).toHaveLength(0);

  const saveCalls = (await getSaveTemplateCalls(page)) as Array<{
    request: SaveTemplateRequest;
  }>;
  expect(saveCalls).toHaveLength(1);
  expect(saveCalls[0].request).toEqual({
    id: 'press',
    name: 'Edited Press',
    group: 'setpiece',
    description: 'Edited description {let press_count = 5}',
    code: DEFAULT_TEMPLATES[0].code,
  });
  await expect(page.getByTestId('template-name-press')).toHaveText(
    'Edited Press',
  );
  await expect(page.getByTestId('template-group-badge-press')).toHaveText(
    taskLabels.templateGroupSetPiece,
  );

  await page.getByTestId('tasks-tab-play').click();
  await expect(page.getByTestId('task-template-name-i_have_ball')).toHaveText(
    'Edited Press',
  );
  await expect(
    page.getByTestId('task-description-i_have_ball'),
  ).toContainText('Edited description');
  await page.getByTestId('task-change-btn-i_have_ball').click();
  await expect(page.getByTestId('task-picker-template-press')).toContainText(
    'Edited Press',
  );
});

test('recovers from a saveTemplate transport error without losing draft and completes a deferred save', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    saveTemplate: [
      { error: { code: 'STORAGE_ERROR', message: 'disk full' } },
      { deferred: true },
    ],
  });
  await openEditor(page);
  await page.getByTestId('tasks-tab-templates').click();
  await page.getByTestId('templates-create-btn').click();
  const nameInput = page.getByTestId('template-modal-name-input');
  const descriptionInput = page.getByTestId(
    'template-modal-description-input',
  );
  await nameInput.fill('Recovered Template');
  await descriptionInput.fill('Draft description');
  await fillTemplateCode(page, 'decision: stop');

  await page.getByTestId('template-modal-save-btn').click();
  await expect(page.getByTestId('editor-error-dialog')).toBeVisible();
  await expect(page.getByTestId('editor-error-message')).toHaveText(
    messages.editor.templateSaveErrors.STORAGE_ERROR,
  );
  await expect(page.getByTestId('template-modal-dialog')).toBeVisible();
  await expect(nameInput).toHaveValue('Recovered Template');
  await expect(descriptionInput).toHaveValue('Draft description');
  await expect(
    page
      .getByTestId('template-modal-code-editor')
      .locator('.cm-line')
      .first(),
  ).toHaveText('decision: stop');

  await page.getByTestId('editor-error-close-btn').click();
  await expect(page.getByTestId('editor-error-dialog')).toHaveCount(0);
  await expect(page.getByTestId('template-modal-dialog')).toBeVisible();
  await expect(nameInput).toHaveValue('Recovered Template');

  await page.getByTestId('template-modal-save-btn').click();
  await expect.poll(() => isSaveTemplatePending(page, 1)).toBe(true);
  await expect(page.getByTestId('template-modal-save-btn')).toBeDisabled();
  await expect(page.getByTestId('template-modal-check-btn')).toBeDisabled();
  await releaseSaveTemplate(page, 1);
  await expect(page.getByTestId('template-modal-dialog')).toHaveCount(0);

  const saveCalls = (await getSaveTemplateCalls(page)) as Array<{
    request: SaveTemplateRequest;
  }>;
  expect(saveCalls).toHaveLength(2);
  for (const call of saveCalls) {
    expect(call.request).toEqual({
      id: null,
      name: 'Recovered Template',
      group: 'play',
      description: 'Draft description',
      code: 'decision: stop',
    });
  }
  expect(await getSaveTeamCalls(page)).toHaveLength(0);
  await expect(
    page.getByTestId('template-name-saved-template-1'),
  ).toHaveText('Recovered Template');
});

// Keep exported helper used in locator setup.
void canvasLocator;
