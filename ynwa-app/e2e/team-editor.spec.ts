import { expect, test, type Page } from '@playwright/test';
import { messages } from '../src/i18n';
import type { TeamDetails } from '../src/api/types';
import {
  formatDiagnosticText,
  type DiagnosticLabels,
} from '../src/editor/codeModel';
import {
  SKILL_IDS,
  SKILL_LEVEL_COLORS,
  getSkillColor,
} from '../src/editor/skillsModel';
import {
  createMockTeamDetails,
  getCheckTeamCalls,
  getGetTeamCalls,
  getSaveTeamCalls,
  isCheckTeamPending,
  isGetTeamPending,
  isSaveTeamPending,
  mockTauriTeams,
  releaseCheckTeam,
  releaseGetTeam,
  releaseSaveTeam,
  type MockTeam,
} from './tauri-mock';

const teams: MockTeam[] = [
  { team_id: 'arsenal', display_name: 'Arsenal' },
  { team_id: 'chelsea', display_name: 'Chelsea' },
];

const errorCheckResult = {
  errors: [
    {
      location: { scope: 'preamble' as const },
      severity: 'error' as const,
      line: 1,
      col: 1,
      message: 'boom',
    },
  ],
  warnings: [],
};

const cleanCheckResult = { errors: [], warnings: [] };

async function openEditor(page: Page, teamName = 'Arsenal') {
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
}

async function expectHome(page: Page) {
  await expect(
    page.getByRole('heading', { name: 'Football::Code' }),
  ).toBeVisible();
  await expect(page.getByTestId('editor-screen')).toHaveCount(0);
}

async function dragSplitter(
  page: Page,
  splitterTestId: string,
  targetX: number,
) {
  const splitter = page.getByTestId(splitterTestId);
  const box = await splitter.boundingBox();
  expect(box).not.toBeNull();
  const startX = box!.x + box!.width / 2;
  const startY = box!.y + box!.height / 2;
  await page.mouse.move(startX, startY);
  await page.mouse.down();
  await page.mouse.move(targetX, startY, { steps: 6 });
  await page.mouse.up();
}

type TeamDetailsLike = TeamDetails;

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

async function clickPitchCell(page: Page, cell: { c: number; r: number }) {
  const point = await pitchCellPoint(page, cell);
  await page.mouse.click(point.x, point.y);
}

async function dragHorizontalSplitter(
  page: Page,
  splitterTestId: string,
  targetY: number,
) {
  const splitter = page.getByTestId(splitterTestId);
  const box = await splitter.boundingBox();
  expect(box).not.toBeNull();
  const startX = box!.x + box!.width / 2;
  const startY = box!.y + box!.height / 2;
  await page.mouse.move(startX, startY);
  await page.mouse.down();
  await page.mouse.move(startX, targetY, { steps: 6 });
  await page.mouse.up();
}

function codeEditor(page: Page, testId: string) {
  return page.getByTestId(testId);
}

function codeEditorContent(page: Page, testId: string) {
  return codeEditor(page, testId).locator('.cm-content');
}

async function codeEditorText(page: Page, testId: string): Promise<string> {
  return (
    await codeEditor(page, testId).locator('.cm-line').allTextContents()
  ).join('\n');
}

async function replaceEditorText(page: Page, testId: string, text: string) {
  await codeEditorContent(page, testId).click();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.insertText(text);
}

async function clearEditorText(page: Page, testId: string) {
  await codeEditorContent(page, testId).click();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Backspace');
}

async function expectEditorText(page: Page, testId: string, expected: string) {
  await expect
    .poll(() => codeEditorText(page, testId))
    .toBe(expected);
}

function codeDiagnosticLabels(): DiagnosticLabels {
  return {
    preamble: messages.editor.code.diagnostic.preamble,
    line: messages.editor.code.diagnostic.line,
    player: messages.editor.code.diagnostic.player,
    handlers: messages.editor.code.handlers,
  };
}

test('deferred loading runs the initial check and shows a clean muted indicator', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails, deferred: true }],
    checkTeam: [{ result: cleanCheckResult, deferred: true }],
  });
  await page.goto('/');
  await openEditor(page);

  expect(await getGetTeamCalls(page)).toEqual([{ teamId: 'arsenal' }]);
  await expect.poll(() => isGetTeamPending(page, 0)).toBe(true);
  const checkButton = page.getByTestId('editor-check-btn');
  const saveButton = page.getByTestId('editor-save-btn');
  const revertButton = page.getByTestId('editor-revert-btn');
  await expect(page.getByTestId('editor-team-name')).toHaveText('Arsenal');
  await expect(checkButton).toBeDisabled();
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  await expect(page.getByTestId('editor-back-btn')).toBeEnabled();

  await releaseGetTeam(page, 0);
  await expect.poll(() => isCheckTeamPending(page, 0)).toBe(true);
  const checkCalls = await getCheckTeamCalls(page);
  expect(checkCalls).toHaveLength(1);
  const request = (checkCalls[0] as { request: { preamble: string; players: unknown[] } })
    .request;
  expect(request.preamble).toBe(teamDetails.preamble);
  expect(request.players).toHaveLength(11);

  await releaseCheckTeam(page, 0);
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
  await expect(checkButton).toBeDisabled();
  await expect(page.getByTestId('editor-check-error-dot')).toHaveCount(0);
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
});

test('initial check compiler errors show a muted button with a bright red dot', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTeam: [{ result: errorCheckResult, deferred: true }],
  });
  await page.goto('/');
  await openEditor(page);
  await expect.poll(() => isCheckTeamPending(page, 0)).toBe(true);

  const checkButton = page.getByTestId('editor-check-btn');
  await expect(checkButton).toBeDisabled();
  await releaseCheckTeam(page, 0);

  await expect(checkButton).toHaveAttribute('data-check-state', 'error');
  await expect(checkButton).toBeDisabled();
  await expect(page.getByTestId('editor-check-error-dot')).toBeVisible();
});

test('getTeam failure shows a localized error modal and closing returns Home', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    getTeam: [
      {
        error: { code: 'STORAGE_ERROR', message: 'disk full' },
        deferred: true,
      },
    ],
  });
  await page.goto('/');
  await openEditor(page);
  await expect.poll(() => isGetTeamPending(page, 0)).toBe(true);
  await releaseGetTeam(page, 0);

  const errorDialog = page.getByTestId('editor-error-dialog');
  await expect(errorDialog).toBeVisible();
  await expect(page.getByTestId('editor-error-message')).toHaveText(
    messages.editor.loadErrors.STORAGE_ERROR,
  );

  await page.getByTestId('editor-error-close-btn').click();
  await expect(errorDialog).toHaveCount(0);
  await expectHome(page);
});

test('checkTeam failure shows a localized error modal and Check retries', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTeam: [
      { error: { code: 'SIMULATION_ERROR', message: 'compiler crashed' } },
      { result: cleanCheckResult },
    ],
  });
  await page.goto('/');
  await openEditor(page);

  const errorDialog = page.getByTestId('editor-error-dialog');
  await expect(errorDialog).toBeVisible();
  await expect(page.getByTestId('editor-error-message')).toHaveText(
    messages.editor.checkErrors.SIMULATION_ERROR,
  );

  await page.getByTestId('editor-error-close-btn').click();
  await expect(errorDialog).toHaveCount(0);
  await expect(page.getByTestId('editor-screen')).toBeVisible();

  const checkButton = page.getByTestId('editor-check-btn');
  await expect(checkButton).toBeEnabled();
  await expect(checkButton).toHaveAttribute('data-check-state', 'stale');
  await checkButton.click();

  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
  await expect(checkButton).toBeDisabled();
  await expect(page.getByTestId('editor-check-error-dot')).toHaveCount(0);
  expect(await getCheckTeamCalls(page)).toHaveLength(2);
});

test('dragging both splitters updates widths within clamped bounds and keeps center usable', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  await openEditor(page);

  const workspace = await page.getByTestId('editor-workspace').boundingBox();
  expect(workspace).not.toBeNull();
  const width = workspace!.width;

  const leftPane = page.getByTestId('editor-left-pane');
  const centerPane = page.getByTestId('editor-center-pane');
  const rightPane = page.getByTestId('editor-right-pane');
  await expect(page.getByTestId('editor-back-btn')).toBeEnabled();

  const initialLeft = await leftPane.boundingBox();
  expect(initialLeft).not.toBeNull();
  expect(initialLeft!.width).toBeCloseTo(340, 0);

  await dragSplitter(
    page,
    'editor-left-splitter',
    workspace!.x + width + 400,
  );
  const maxLeft = Math.min(width * 0.54, width - 10 - 280 - 260);
  const clampedLeft = await leftPane.boundingBox();
  expect(clampedLeft).not.toBeNull();
  expect(clampedLeft!.width).toBeLessThanOrEqual(maxLeft + 1);
  expect(clampedLeft!.width).toBeGreaterThanOrEqual(260);
  const centerAfterLeft = await centerPane.boundingBox();
  expect(centerAfterLeft).not.toBeNull();
  expect(centerAfterLeft!.width).toBeGreaterThanOrEqual(259.5);

  await dragSplitter(page, 'editor-left-splitter', workspace!.x - 400);
  const minLeft = await leftPane.boundingBox();
  expect(minLeft).not.toBeNull();
  expect(minLeft!.width).toBeGreaterThanOrEqual(259.5);
  expect(minLeft!.width).toBeLessThanOrEqual(260.5);

  await dragSplitter(
    page,
    'editor-right-splitter',
    workspace!.x - 400,
  );
  const maxRight = width - 260 - 10 - 260;
  const clampedRight = await rightPane.boundingBox();
  expect(clampedRight).not.toBeNull();
  expect(clampedRight!.width).toBeLessThanOrEqual(width * 0.44 + 1);
  expect(clampedRight!.width).toBeLessThanOrEqual(maxRight + 1);
  const centerAfterRight = await centerPane.boundingBox();
  expect(centerAfterRight).not.toBeNull();
  expect(centerAfterRight!.width).toBeGreaterThanOrEqual(259.5);

  await dragSplitter(
    page,
    'editor-right-splitter',
    workspace!.x + width + 400,
  );
  const minRight = await rightPane.boundingBox();
  expect(minRight).not.toBeNull();
  expect(minRight!.width).toBeGreaterThanOrEqual(219.5);
  expect(minRight!.width).toBeLessThanOrEqual(220.5);
  const centerAfterMinRight = await centerPane.boundingBox();
  expect(centerAfterMinRight).not.toBeNull();
  expect(centerAfterMinRight!.width).toBeGreaterThanOrEqual(259.5);
});

test('collapsing and expanding the right inspector preserves its previous width', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  await openEditor(page);

  const rightPane = page.getByTestId('editor-right-pane');
  const centerPane = page.getByTestId('editor-center-pane');
  const actions = page.getByTestId('editor-toolbar-actions');
  const backButton = page.getByTestId('editor-back-btn');
  const splitter = page.getByTestId('editor-right-splitter');
  await expect(splitter).toBeVisible();

  const actionsBox = await actions.boundingBox();
  const centerBox = await centerPane.boundingBox();
  const backBox = await backButton.boundingBox();
  expect(actionsBox).not.toBeNull();
  expect(centerBox).not.toBeNull();
  expect(backBox).not.toBeNull();
  expect(
    Math.abs(
      actionsBox!.x + actionsBox!.width - (centerBox!.x + centerBox!.width),
    ),
  ).toBeLessThanOrEqual(1);
  const expandedGapToBack = backBox!.x - (actionsBox!.x + actionsBox!.width);
  expect(expandedGapToBack).toBeGreaterThan(40);

  const splitterBox = await splitter.boundingBox();
  expect(splitterBox).not.toBeNull();
  await dragSplitter(page, 'editor-right-splitter', splitterBox!.x - 60);
  const expandedBox = await rightPane.boundingBox();
  expect(expandedBox).not.toBeNull();
  const draggedActionsBox = await actions.boundingBox();
  const draggedCenterBox = await centerPane.boundingBox();
  expect(draggedActionsBox).not.toBeNull();
  expect(draggedCenterBox).not.toBeNull();
  expect(
    Math.abs(
      draggedActionsBox!.x +
        draggedActionsBox!.width -
        (draggedCenterBox!.x + draggedCenterBox!.width),
    ),
  ).toBeLessThanOrEqual(1);
  const draggedGapToBack =
    backBox!.x - (draggedActionsBox!.x + draggedActionsBox!.width);

  const collapseButton = page.getByTestId('editor-collapse-inspector-btn');
  await expect(collapseButton).toHaveText('»');
  await expect(
    page.getByTestId('editor-right-pane').getByRole('heading'),
  ).toHaveCount(0);
  await collapseButton.click();

  await expect(splitter).toHaveCount(0);
  await expect(collapseButton).toHaveCount(0);
  const expandButton = page.getByTestId('editor-expand-inspector-btn');
  await expect(expandButton).toBeVisible();
  await expect(expandButton).toHaveText('«');
  await expect(
    page.getByTestId('editor-right-pane').getByRole('heading'),
  ).toHaveCount(0);
  const collapsedBox = await rightPane.boundingBox();
  expect(collapsedBox).not.toBeNull();
  expect(collapsedBox!.width).toBeCloseTo(34, 0);

  const collapsedActionsBox = await actions.boundingBox();
  const collapsedBackBox = await backButton.boundingBox();
  expect(collapsedActionsBox).not.toBeNull();
  expect(collapsedBackBox).not.toBeNull();
  expect(collapsedActionsBox!.x).toBeCloseTo(draggedActionsBox!.x, 0);
  expect(
    collapsedBackBox!.x - (collapsedActionsBox!.x + collapsedActionsBox!.width),
  ).toBeCloseTo(draggedGapToBack, 0);

  await expandButton.click();
  await expect(splitter).toHaveCount(1);
  await expect(collapseButton).toBeVisible();
  const restoredBox = await rightPane.boundingBox();
  expect(restoredBox).not.toBeNull();
  expect(restoredBox!.width).toBeCloseTo(expandedBox!.width, 0);
});

test('exits immediately while getTeam is loading and discards the late response', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ deferred: true }],
  });
  await page.goto('/');
  await openEditor(page);
  await expect.poll(() => isGetTeamPending(page, 0)).toBe(true);

  await page.getByTestId('editor-back-btn').click();
  await expect(page.getByTestId('editor-exit-dialog')).toHaveCount(0);
  await expectHome(page);

  await releaseGetTeam(page, 0);
  await expectHome(page);
  await expect(page.getByTestId('editor-error-dialog')).toHaveCount(0);
});

test('exits immediately while checkTeam is in flight and discards the late response', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTeam: [{ deferred: true }],
  });
  await page.goto('/');
  await openEditor(page);
  await expect.poll(() => isCheckTeamPending(page, 0)).toBe(true);

  await page.getByTestId('editor-back-btn').click();
  await expect(page.getByTestId('editor-exit-dialog')).toHaveCount(0);
  await expectHome(page);

  await releaseCheckTeam(page, 0);
  await expectHome(page);
  await expect(page.getByTestId('editor-error-dialog')).toHaveCount(0);
});


test('pitch mode switching preserves canvas height and swaps the bottom bar', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  await openEditor(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );
  const canvas = await waitForPitchCanvas(page);
  const initialBox = await canvas.boundingBox();
  expect(initialBox).not.toBeNull();

  await expect(canvas).toHaveAttribute('data-pitch-mode', 'play_attack');
  const legend = page.getByTestId('pitch-legend');
  await expect(legend).toContainText(messages.editor.pitch.legendBase);
  await expect(legend).toContainText(messages.editor.pitch.legendAttack);
  await expect(page.getByTestId('pitch-taker-slot')).toHaveCount(0);
  await expect(page.getByTestId('pitch-opp-caption')).toHaveCount(0);

  await page.getByTestId('pitch-mode-play_defence').click();
  await expect(canvas).toHaveAttribute('data-pitch-mode', 'play_defence');
  await expect(legend).toContainText(messages.editor.pitch.legendDefence);
  const defenceBox = await canvas.boundingBox();
  expect(defenceBox).not.toBeNull();
  expect(defenceBox!.height).toBeCloseTo(initialBox!.height, 0);

  await page.getByTestId('pitch-mode-kick_off_own').click();
  await expect(canvas).toHaveAttribute('data-pitch-mode', 'kick_off_own');
  await expect(page.getByTestId('pitch-taker-slot')).toBeVisible();
  await expect(page.getByTestId('pitch-legend')).toHaveCount(0);
  await expect(page.getByTestId('pitch-opp-caption')).toHaveCount(0);
  await expect(page.getByTestId('pitch-taker-badge')).toContainText(
    messages.editor.pitch.takerBadge(10),
  );
  const kickOffBox = await canvas.boundingBox();
  expect(kickOffBox).not.toBeNull();
  expect(kickOffBox!.height).toBeCloseTo(initialBox!.height, 0);

  await page.getByTestId('pitch-mode-corner_opp_right').click();
  await expect(canvas).toHaveAttribute('data-pitch-mode', 'corner_opp_right');
  await expect(page.getByTestId('pitch-opp-caption')).toHaveText(
    messages.editor.pitch.oppSetPieceCaption,
  );
  await expect(page.getByTestId('pitch-taker-slot')).toHaveCount(0);
  await expect(page.getByTestId('pitch-legend')).toHaveCount(0);
  const cornerBox = await canvas.boundingBox();
  expect(cornerBox).not.toBeNull();
  expect(cornerBox!.height).toBeCloseTo(initialBox!.height, 0);
});

test('dragging a pitch marker enables save and revert, revert restores positions without rechecking, and save persists positions', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTeam: [{ result: cleanCheckResult }],
    saveTeam: [{ deferred: true }],
  });
  await page.goto('/');
  await openEditor(page);
  const checkButton = page.getByTestId('editor-check-btn');
  const saveButton = page.getByTestId('editor-save-btn');
  const revertButton = page.getByTestId('editor-revert-btn');
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  await waitForPitchCanvas(page);

  await dragPitchMarker(page, { c: 2, r: 5 }, { c: 6, r: 20 });
  await expect(saveButton).toBeEnabled();
  await expect(revertButton).toBeEnabled();
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
  await expect(checkButton).toBeDisabled();
  expect(await getCheckTeamCalls(page)).toHaveLength(1);

  await revertButton.click();
  await page.getByTestId('editor-revert-confirm-btn').click();
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  expect(await getCheckTeamCalls(page)).toHaveLength(1);
  await expect(canvasLocator(page)).toHaveAttribute('data-selected-player', '1');

  await dragPitchMarker(page, { c: 2, r: 5 }, { c: 7, r: 20 });
  await expect(saveButton).toBeEnabled();
  await saveButton.click();
  await expect.poll(() => isSaveTeamPending(page, 0)).toBe(true);
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  expect(await getCheckTeamCalls(page)).toHaveLength(1);

  const saveCalls = await getSaveTeamCalls(page);
  expect(saveCalls).toHaveLength(1);
  const request = (
    saveCalls[0] as {
      request: { team_id: string; team: TeamDetailsLike };
    }
  ).request;
  expect(request.team_id).toBe('arsenal');
  const playerOne = request.team.players.find((player) => player.number === 1);
  expect(playerOne?.play_positions.basic).toBe('G20');
  expect(playerOne?.set_piece_positions['kick off own']).toBe('B5');

  await releaseSaveTeam(page, 0);
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
});

test('reassigning the on_ball set-piece taker via the bottom bar swaps roles and saves the payload', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTeam: [{ result: cleanCheckResult }],
    saveTeam: [{}],
  });
  await page.goto('/');
  await openEditor(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );
  const canvas = await waitForPitchCanvas(page);

  await page.getByTestId('pitch-mode-kick_off_own').click();
  await expect(canvas).toHaveAttribute('data-pitch-mode', 'kick_off_own');
  await expect(canvas).toHaveAttribute('data-taker-player', '10');
  const assignButton = page.getByTestId('pitch-assign-taker-btn');
  await expect(assignButton).toBeEnabled();
  await expect(assignButton).toHaveText(messages.editor.pitch.assignTaker(1));

  await assignButton.click();
  await expect(canvas).toHaveAttribute('data-taker-player', '1');
  await expect(page.getByTestId('pitch-taker-badge')).toContainText(
    messages.editor.pitch.takerBadge(1),
  );
  await expect(assignButton).toBeDisabled();
  await expect(page.getByTestId('editor-save-btn')).toBeEnabled();
  await expect(page.getByTestId('editor-revert-btn')).toBeEnabled();
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );

  await page.getByTestId('editor-save-btn').click();
  await expect
    .poll(async () => (await getSaveTeamCalls(page)).length)
    .toBe(1);
  const saveCalls = await getSaveTeamCalls(page);
  const request = (
    saveCalls[0] as {
      request: { team_id: string; team: TeamDetailsLike };
    }
  ).request;
  expect(request.team_id).toBe('arsenal');
  const playerOne = request.team.players.find((player) => player.number === 1);
  const playerTen = request.team.players.find((player) => player.number === 10);
  expect(playerOne?.set_piece_positions['kick off own']).toBe('on_ball');
  expect(playerTen?.set_piece_positions['kick off own']).toBe('B5');
  expect(await getCheckTeamCalls(page)).toHaveLength(1);
});

test('selecting a player, editing handler and preamble code, checking errors, fixing, dragging the errors splitter, and reverting', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  const playerNine = teamDetails.players.find((player) => player.number === 9)!;
  playerNine.play_positions.basic = 'J30';
  playerNine.handlers.i_have_ball = 'decision: pass_to teammate 7';
  const handlerAndPreambleErrors = {
    errors: [
      {
        location: { scope: 'preamble' as const },
        severity: 'error' as const,
        line: 1,
        col: 1,
        message: 'preamble boom',
      },
      {
        location: {
          scope: 'handler' as const,
          player: 9,
          handler: 'i_have_ball' as const,
        },
        severity: 'error' as const,
        line: 2,
        col: 3,
        message: 'handler boom',
      },
    ],
    warnings: [],
  };
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [
      { result: cleanCheckResult },
      { result: handlerAndPreambleErrors },
      { result: cleanCheckResult },
    ],
  });
  await page.goto('/');
  await openEditor(page);
  await waitForPitchCanvas(page);
  const checkButton = page.getByTestId('editor-check-btn');
  const saveButton = page.getByTestId('editor-save-btn');
  const revertButton = page.getByTestId('editor-revert-btn');
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');

  const playerPill = page.getByTestId('code-player-pill');
  await expect(playerPill).toBeVisible();
  await expect(playerPill).toHaveText('#01');
  await expect(
    page.getByTestId('code-tab-play').locator('[data-testid="code-player-pill"]'),
  ).toHaveCount(0);

  await clickPitchCell(page, { c: 10, r: 30 });
  await expect(page.getByTestId('tactical-pitch-canvas')).toHaveAttribute(
    'data-selected-player',
    '9',
  );
  await expect(playerPill).toHaveText('#09');
  await expect(
    page.getByTestId('code-tab-setpiece').locator('[data-testid="code-player-pill"]'),
  ).toHaveCount(0);
  await expectEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: pass_to teammate 7',
  );
  await expect(saveButton).toBeDisabled();

  await page.getByTestId('code-tab-setpiece').click();
  await expect(playerPill).toBeVisible();
  await expect(playerPill).toHaveText('#09');
  await expectEditorText(
    page,
    'handler-textarea-i_have_set_piece',
    playerNine.handlers.i_have_set_piece,
  );
  await page.getByTestId('code-tab-play').click();
  await expect(page.getByTestId('handler-textarea-i_have_ball')).toBeVisible();

  await replaceEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: pass_to teammate 11',
  );
  await expect(checkButton).toHaveAttribute('data-check-state', 'stale');
  await expect(checkButton).toBeEnabled();
  await expect(saveButton).toBeEnabled();
  await expect(revertButton).toBeEnabled();

  await page.getByTestId('code-tab-preamble').click();
  await expect(page.getByTestId('code-player-pill')).toHaveCount(0);
  await expectEditorText(page, 'preamble-textarea', teamDetails.preamble);
  await replaceEditorText(
    page,
    'preamble-textarea',
    'let press_distance = 20',
  );
  await expectEditorText(page, 'preamble-textarea', 'let press_distance = 20');

  await checkButton.click();
  await expect(checkButton).toHaveAttribute('data-check-state', 'error');
  await expect(page.getByTestId('editor-check-error-dot')).toBeVisible();
  const errorsPanel = page.getByTestId('code-errors-panel');
  await expect(errorsPanel).toHaveAttribute('data-errors-open', 'true');
  const labels = codeDiagnosticLabels();
  const errorItems = page.getByTestId('code-error-item');
  await expect(errorItems).toHaveCount(2);
  await expect(errorItems.nth(0)).toHaveText(
    formatDiagnosticText(handlerAndPreambleErrors.errors[0], labels),
  );
  await expect(errorItems.nth(1)).toHaveText(
    formatDiagnosticText(handlerAndPreambleErrors.errors[1], labels),
  );

  await page.getByTestId('code-tab-play').click();
  await expect(page.getByTestId('code-player-pill')).toHaveText('#09');
  await expect(
    page.getByTestId('handler-error-badge-i_have_ball'),
  ).toHaveText('!');

  const initialPanelBox = await errorsPanel.boundingBox();
  expect(initialPanelBox).not.toBeNull();
  expect(initialPanelBox!.height).toBeCloseTo(150, 0);
  const splitterBox = await page
    .getByTestId('code-errors-splitter')
    .boundingBox();
  expect(splitterBox).not.toBeNull();
  await dragHorizontalSplitter(
    page,
    'code-errors-splitter',
    splitterBox!.y + splitterBox!.height / 2 - 300,
  );
  const expandedBox = await errorsPanel.boundingBox();
  expect(expandedBox).not.toBeNull();
  expect(expandedBox!.height).toBeCloseTo(320, 0);
  const splitterBox2 = await page
    .getByTestId('code-errors-splitter')
    .boundingBox();
  expect(splitterBox2).not.toBeNull();
  await dragHorizontalSplitter(
    page,
    'code-errors-splitter',
    splitterBox2!.y + splitterBox2!.height / 2 + 500,
  );
  const collapsedHeightBox = await errorsPanel.boundingBox();
  expect(collapsedHeightBox).not.toBeNull();
  expect(collapsedHeightBox!.height).toBeCloseTo(90, 0);

  await replaceEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: shoot_to_goal',
  );
  await expect(checkButton).toHaveAttribute('data-check-state', 'stale');
  await expect(page.getByTestId('editor-check-error-dot')).toHaveCount(0);
  await checkButton.click();
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
  await expect(page.getByTestId('editor-check-error-dot')).toHaveCount(0);
  await expect(page.getByTestId('code-error-item')).toHaveCount(0);
  await expect(
    page.getByTestId('handler-error-badge-i_have_ball'),
  ).toHaveCount(0);
  await page.getByTestId('code-tab-preamble').click();
  await expect(page.getByTestId('code-errors-clean')).toHaveText(
    messages.editor.code.cleanStatus,
  );

  const checksBeforeRevert = await getCheckTeamCalls(page);
  expect(checksBeforeRevert).toHaveLength(3);
  await revertButton.click();
  await page.getByTestId('editor-revert-confirm-btn').click();
  await expect
    .poll(async () => (await getCheckTeamCalls(page)).length)
    .toBe(4);
  const checkCalls = await getCheckTeamCalls(page);
  const lastCheckRequest = checkCalls[3] as {
    request: {
      preamble: string;
      players: Array<{ number: number; handlers: Record<string, string> }>;
    };
  };
  expect(lastCheckRequest.request.preamble).toBe(teamDetails.preamble);
  expect(
    lastCheckRequest.request.players.find((player) => player.number === 9)
      ?.handlers.i_have_ball,
  ).toBe('decision: pass_to teammate 7');
  await expectEditorText(page, 'preamble-textarea', teamDetails.preamble);
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
});

test('saving edited handler and preamble code sends save_team without re-checking', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
    saveTeam: [{}],
  });
  await page.goto('/');
  await openEditor(page);
  const checkButton = page.getByTestId('editor-check-btn');
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');

  await replaceEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: shoot_to_goal',
  );
  await page.getByTestId('code-tab-preamble').click();
  await replaceEditorText(
    page,
    'preamble-textarea',
    'let press_distance = 21',
  );
  await page.getByTestId('editor-save-btn').click();

  await expect
    .poll(async () => (await getSaveTeamCalls(page)).length)
    .toBe(1);
  const saveCalls = await getSaveTeamCalls(page);
  const request = (
    saveCalls[0] as {
      request: { team_id: string; team: TeamDetailsLike };
    }
  ).request;
  expect(request.team_id).toBe('arsenal');
  expect(request.team.preamble).toBe('let press_distance = 21');
  expect(
    request.team.players.find((player) => player.number === 1)?.handlers
      .i_have_ball,
  ).toBe('decision: shoot_to_goal');
  expect(await getCheckTeamCalls(page)).toHaveLength(1);
  await expect(page.getByTestId('editor-save-btn')).toBeDisabled();
  await expect(page.getByTestId('editor-revert-btn')).toBeDisabled();
});

test('save_team error injection shows a localized modal and preserves the draft for retry', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    checkTeam: [{ result: cleanCheckResult }],
    saveTeam: [
      { error: { code: 'STORAGE_ERROR', message: 'disk full' } },
      {},
    ],
  });
  await page.goto('/');
  await openEditor(page);
  const checkButton = page.getByTestId('editor-check-btn');
  const saveButton = page.getByTestId('editor-save-btn');
  const revertButton = page.getByTestId('editor-revert-btn');
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
  await waitForPitchCanvas(page);

  await dragPitchMarker(page, { c: 2, r: 5 }, { c: 6, r: 20 });
  await expect(saveButton).toBeEnabled();
  await saveButton.click();

  const errorDialog = page.getByTestId('editor-error-dialog');
  await expect(errorDialog).toBeVisible();
  await expect(page.getByTestId('editor-error-message')).toHaveText(
    messages.editor.saveErrors.STORAGE_ERROR,
  );
  await page.getByTestId('editor-error-close-btn').click();
  await expect(errorDialog).toHaveCount(0);
  await expect(page.getByTestId('editor-screen')).toBeVisible();
  await expect(saveButton).toBeEnabled();
  await expect(revertButton).toBeEnabled();
  await expect(checkButton).toHaveAttribute('data-check-state', 'ok');
  expect(await getCheckTeamCalls(page)).toHaveLength(1);

  await saveButton.click();
  await expect
    .poll(async () => (await getSaveTeamCalls(page)).length)
    .toBe(2);
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  const saveCalls = await getSaveTeamCalls(page);
  for (const call of saveCalls) {
    const request = (
      call as { request: { team: TeamDetailsLike } }
    ).request;
    const playerOne = request.team.players.find(
      (player) => player.number === 1,
    );
    expect(playerOne?.play_positions.basic).toBe('F20');
  }
  expect(await getCheckTeamCalls(page)).toHaveLength(1);
});

test('right skills inspector renders compact team budget and 5 two-row skill rows with 50 interactive cubes inside the three-section accordion', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
  });
  await page.goto('/');
  await openEditor(page);

  const inspector = page.getByTestId('inspector-accordion');
  await expect(inspector).toBeVisible();
  const sections = inspector.locator(
    '[data-testid="inspector-skills-section"], [data-testid^="inspector-help-section-"]',
  );
  await expect(sections).toHaveCount(3);
  expect(
    await sections.evaluateAll((sectionEls) =>
      sectionEls.map((section) => section.getAttribute('data-testid')),
    ),
  ).toEqual([
    'inspector-skills-section',
    'inspector-help-section-stdlib',
    'inspector-help-section-language',
  ]);
  await expect(page.getByTestId('inspector-skills-header')).toHaveAttribute(
    'aria-expanded',
    'true',
  );
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(1),
  );
  await expect(page.getByTestId('inspector-help-header-stdlib')).toHaveAttribute(
    'aria-expanded',
    'false',
  );
  await expect(
    page.getByTestId('inspector-help-header-language'),
  ).toHaveAttribute('aria-expanded', 'false');
  await expect(page.getByTestId('inspector-help-title-stdlib')).toHaveText(
    messages.editor.help[0].title,
  );
  await expect(page.getByTestId('inspector-help-title-language')).toHaveText(
    messages.editor.help[1].title,
  );
  await expect(page.getByTestId('inspector-help-body-stdlib')).toHaveCount(0);
  await expect(page.getByTestId('inspector-help-body-language')).toHaveCount(0);
  await expect(page.getByTestId('editor-toolbar').getByRole('button')).toHaveCount(
    4,
  );

  const budget = page.getByTestId('inspector-team-budget');
  await expect(budget).toHaveAttribute('data-over-budget', 'false');
  await expect(page.getByTestId('inspector-team-budget-label')).toHaveText(
    messages.editor.skills.teamBudget,
  );
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '275 / 500',
  );
  await expect(page.getByTestId('inspector-team-budget-status')).toHaveText(
    messages.editor.skills.remaining(225),
  );

  const rows = inspector.locator('[data-testid^="inspector-skill-row-"]');
  await expect(rows).toHaveCount(5);
  const playerOne = teamDetails.players.find(
    (player) => player.number === 1,
  )!;
  for (const skillId of SKILL_IDS) {
    const row = page.getByTestId(`inspector-skill-row-${skillId}`);
    const value = playerOne.static_attributes[skillId];
    await expect(row).toContainText(messages.editor.skills.items[skillId].name);
    await expect(
      row.getByTestId(`inspector-skill-head-${skillId}`),
    ).toBeVisible();
    await expect(
      row.getByTestId(`inspector-skill-cubes-${skillId}`),
    ).toBeVisible();
    const cubes = row.locator('[data-testid^="inspector-skill-cube-"]');
    await expect(cubes).toHaveCount(10);
    await expect(row.locator('.inspector-skill-cube.filled')).toHaveCount(
      value / 10,
    );
    const stepCosts = await cubes.evaluateAll((cubeEls) =>
      cubeEls.map((cube) => cube.textContent?.trim() ?? ''),
    );
    expect([...new Set(stepCosts)].sort()).toEqual(['0', '1', '2', '4', '8']);
    const cubeColors = await cubes.evaluateAll((cubeEls) =>
      cubeEls.map((cube) =>
        (cube as HTMLElement).style.getPropertyValue('--cube-color').trim(),
      ),
    );
    expect(cubeColors).toEqual([...SKILL_LEVEL_COLORS]);
    const valueLocator = page.getByTestId(`inspector-skill-val-${skillId}`);
    await expect(valueLocator).toHaveText(String(value));
    expect(
      await valueLocator.evaluate((el) =>
        (el as HTMLElement).style.getPropertyValue('--bar-val-color').trim(),
      ),
    ).toBe(getSkillColor(value));
  }

  await expect(inspector.getByRole('button')).toHaveCount(53);
  await expect(inspector.locator('textarea, input, select')).toHaveCount(0);
});

test('help inspector sections expand with localized reference content and selectable text and preserve open state across rail collapse', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
  });
  await page.goto('/');
  await openEditor(page);

  const stdlibHeader = page.getByTestId('inspector-help-header-stdlib');
  const languageHeader = page.getByTestId('inspector-help-header-language');
  await stdlibHeader.click();
  await languageHeader.click();
  await expect(page.getByTestId('inspector-skills-header')).toHaveAttribute(
    'aria-expanded',
    'true',
  );
  await expect(stdlibHeader).toHaveAttribute('aria-expanded', 'true');
  await expect(languageHeader).toHaveAttribute('aria-expanded', 'true');

  for (const doc of messages.editor.help) {
    const body = page.getByTestId(`inspector-help-body-${doc.id}`);
    await expect(body).toBeVisible();
    expect(
      await body
        .getByTestId('inspector-help-group-title')
        .evaluateAll((titleEls) =>
          titleEls.map((titleEl) => titleEl.textContent?.trim() ?? ''),
        ),
    ).toEqual(doc.groups.map((group) => group.title));
  }

  const stdlibBody = page.getByTestId('inspector-help-body-stdlib');
  const firstEntry = messages.editor.help[0].groups
    .flatMap((group) => group.blocks)
    .flatMap((block) => (block.kind === 'entries' ? block.items : []))[0];
  expect(firstEntry).toBeDefined();
  await expect(
    stdlibBody.getByTestId('inspector-help-entry-signature').first(),
  ).toHaveText(firstEntry!.signature);
  await expect(
    stdlibBody.getByTestId('inspector-help-entry-description').first(),
  ).not.toBeEmpty();

  const languageBody = page.getByTestId('inspector-help-body-language');
  const firstCodeBlock = messages.editor.help[1].groups
    .flatMap((group) => group.blocks)
    .find((block) => block.kind === 'code');
  expect(firstCodeBlock?.kind).toBe('code');
  if (firstCodeBlock?.kind === 'code') {
    const codeBlock = languageBody.getByTestId('inspector-help-code').first();
    await expect(codeBlock).toBeVisible();
    expect(await codeBlock.locator('code').textContent()).toBe(
      firstCodeBlock.code,
    );
    expect(
      await codeBlock.evaluate((el) => getComputedStyle(el).overflowX),
    ).toBe('auto');
  }

  expect(
    await stdlibBody.evaluate((el) => getComputedStyle(el).userSelect),
  ).toBe('text');
  expect(
    await stdlibBody
      .getByTestId('inspector-help-entry-description')
      .first()
      .evaluate((el) => getComputedStyle(el).userSelect),
  ).toBe('text');

  await page.getByTestId('editor-collapse-inspector-btn').click();
  await expect(page.getByTestId('inspector-accordion')).toHaveCount(0);
  await expect(page.getByTestId('inspector-help-body-stdlib')).toHaveCount(0);
  await expect(page.getByTestId('inspector-help-body-language')).toHaveCount(0);

  await page.getByTestId('editor-expand-inspector-btn').click();
  await expect(page.getByTestId('inspector-help-header-stdlib')).toHaveAttribute(
    'aria-expanded',
    'true',
  );
  await expect(
    page.getByTestId('inspector-help-header-language'),
  ).toHaveAttribute('aria-expanded', 'true');
  await expect(page.getByTestId('inspector-help-body-stdlib')).toBeVisible();
  await expect(page.getByTestId('inspector-help-body-language')).toBeVisible();
});

test('selecting a pitch player and clicking the on_ball taker badge updates the skills inspector', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  const playerNine = teamDetails.players.find(
    (player) => player.number === 9,
  )!;
  playerNine.play_positions.basic = 'J30';
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
  });
  await page.goto('/');
  await openEditor(page);
  const canvas = await waitForPitchCanvas(page);
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(1),
  );

  await clickPitchCell(page, { c: 10, r: 30 });
  await expect(canvas).toHaveAttribute('data-selected-player', '9');
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(9),
  );
  for (const skillId of SKILL_IDS) {
    await expect(
      page.getByTestId(`inspector-skill-val-${skillId}`),
    ).toHaveText(String(playerNine.static_attributes[skillId]));
  }

  await page.getByTestId('pitch-mode-kick_off_own').click();
  const takerBadge = page.getByTestId('pitch-taker-badge');
  await expect(takerBadge).toContainText(messages.editor.pitch.takerBadge(10));
  await takerBadge.click();
  await expect(canvas).toHaveAttribute('data-selected-player', '10');
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(10),
  );
  const playerTen = teamDetails.players.find(
    (player) => player.number === 10,
  )!;
  for (const skillId of SKILL_IDS) {
    await expect(
      page.getByTestId(`inspector-skill-val-${skillId}`),
    ).toHaveText(String(playerTen.static_attributes[skillId]));
  }
});

test('skills accordion toggles independently and right panel collapse hides and restores the inspector', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  const playerNine = teamDetails.players.find(
    (player) => player.number === 9,
  )!;
  playerNine.play_positions.basic = 'J30';
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
  });
  await page.goto('/');
  await openEditor(page);
  await waitForPitchCanvas(page);
  await clickPitchCell(page, { c: 10, r: 30 });
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(9),
  );

  const header = page.getByTestId('inspector-skills-header');
  const rows = page.locator('[data-testid^="inspector-skill-row-"]');
  await expect(header).toHaveAttribute('aria-expanded', 'true');
  await expect(page.getByTestId('inspector-team-budget')).toBeVisible();
  await expect(rows).toHaveCount(5);

  await header.click();
  await expect(header).toHaveAttribute('aria-expanded', 'false');
  await expect(page.getByTestId('inspector-team-budget')).toHaveCount(0);
  await expect(rows).toHaveCount(0);
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(9),
  );

  await header.click();
  await expect(header).toHaveAttribute('aria-expanded', 'true');
  await expect(page.getByTestId('inspector-team-budget')).toBeVisible();
  await expect(rows).toHaveCount(5);

  const collapseButton = page.getByTestId('editor-collapse-inspector-btn');
  await expect(collapseButton).toHaveText('»');
  await collapseButton.click();
  await expect(page.getByTestId('inspector-accordion')).toHaveCount(0);
  await expect(page.getByTestId('inspector-skills-title')).toHaveCount(0);

  const expandButton = page.getByTestId('editor-expand-inspector-btn');
  await expect(expandButton).toBeVisible();
  await expect(expandButton).toHaveText('«');
  await expandButton.click();
  await expect(page.getByTestId('inspector-accordion')).toBeVisible();
  await expect(page.getByTestId('inspector-skills-title')).toHaveText(
    messages.editor.skills.sectionTitle(9),
  );
  await expect(page.getByTestId('inspector-skills-header')).toHaveAttribute(
    'aria-expanded',
    'true',
  );
  await expect(rows).toHaveCount(5);
});

test('inline inspector soft-cap overflow blocks Save in red, shows the collapsed rail indicator, and saves via save_team with revert', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  teamDetails.skill_budget = 300;
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
    saveTeam: [{}],
  });
  await page.goto('/');
  await openEditor(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );

  const saveButton = page.getByTestId('editor-save-btn');
  const revertButton = page.getByTestId('editor-revert-btn');
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '275 / 300',
  );
  await expect(saveButton).toBeDisabled();
  await expect(saveButton).toHaveAttribute('data-over-budget', 'false');

  await page.getByTestId('inspector-skill-cube-speed_rate-100').click();
  await expect(page.getByTestId('inspector-skill-val-speed_rate')).toHaveText(
    '100',
  );
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '301 / 300',
  );
  await expect(page.getByTestId('inspector-team-budget')).toHaveAttribute(
    'data-over-budget',
    'true',
  );
  await expect(page.getByTestId('inspector-team-budget-status')).toHaveText(
    messages.editor.skills.overBudget(1),
  );
  await expect(saveButton).toBeDisabled();
  await expect(saveButton).toHaveClass(/is-over-budget/);
  await expect(saveButton).toHaveAttribute('data-over-budget', 'true');
  await expect(saveButton).toHaveAttribute(
    'title',
    messages.editor.skills.overBudget(1),
  );
  await expect(revertButton).toBeEnabled();

  await page.getByTestId('editor-collapse-inspector-btn').click();
  await expect(
    page
      .getByTestId('editor-right-expand-rail')
      .getByTestId('editor-right-rail-over-budget'),
  ).toBeVisible();
  await page.getByTestId('editor-expand-inspector-btn').click();
  await expect(page.getByTestId('editor-right-rail-over-budget')).toHaveCount(0);

  await page.getByTestId('inspector-skill-cube-speed_rate-50').click();
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '275 / 300',
  );
  await expect(page.getByTestId('inspector-team-budget')).toHaveAttribute(
    'data-over-budget',
    'false',
  );
  await expect(saveButton).toBeEnabled();
  await expect(saveButton).not.toHaveClass(/is-over-budget/);
  await expect(saveButton).toHaveAttribute('data-over-budget', 'false');
  await expect(saveButton).not.toHaveAttribute('title');

  await page.getByTestId('inspector-skill-cube-speed_rate-60').click();
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '277 / 300',
  );
  await saveButton.click();
  await expect
    .poll(async () => (await getSaveTeamCalls(page)).length)
    .toBe(1);
  const saveCalls = await getSaveTeamCalls(page);
  const request = (
    saveCalls[0] as { request: { team_id: string; team: TeamDetailsLike } }
  ).request;
  expect(request.team_id).toBe('arsenal');
  expect(
    request.team.players.find((player) => player.number === 1)
      ?.static_attributes.speed_rate,
  ).toBe(60);
  expect(await getCheckTeamCalls(page)).toHaveLength(1);
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
  await expect(page.getByTestId('inspector-skill-val-speed_rate')).toHaveText(
    '60',
  );

  await page.getByTestId('inspector-skill-cube-speed_rate-70').click();
  await expect(saveButton).toBeEnabled();
  await revertButton.click();
  await page.getByTestId('editor-revert-confirm-btn').click();
  await expect(page.getByTestId('inspector-skill-val-speed_rate')).toHaveText(
    '60',
  );
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '277 / 300',
  );
  expect(await getCheckTeamCalls(page)).toHaveLength(1);
  await expect(saveButton).toBeDisabled();
  await expect(revertButton).toBeDisabled();
});

test('unlimited team displays the no-limit budget bar and keeps Save enabled at any valid skill combination', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  teamDetails.skill_budget = null;
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
    saveTeam: [{}],
  });
  await page.goto('/');
  await openEditor(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );

  await expect(page.getByTestId('inspector-team-budget-label')).toHaveText(
    messages.editor.skills.unlimited,
  );
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '275 / 1705',
  );
  await expect(page.getByTestId('inspector-team-budget')).toHaveAttribute(
    'data-over-budget',
    'false',
  );
  await expect(page.getByTestId('inspector-team-budget-status')).toHaveCount(0);

  for (const skillId of SKILL_IDS) {
    await page.getByTestId(`inspector-skill-cube-${skillId}-100`).click();
  }
  await expect(page.getByTestId('inspector-team-budget-spent')).toHaveText(
    '405 / 1705',
  );
  const saveButton = page.getByTestId('editor-save-btn');
  await expect(saveButton).toBeEnabled();
  await expect(saveButton).not.toHaveClass(/is-over-budget/);
  await expect(saveButton).toHaveAttribute('data-over-budget', 'false');

  await page.getByTestId('editor-collapse-inspector-btn').click();
  await expect(page.getByTestId('editor-right-rail-over-budget')).toHaveCount(0);
  await page.getByTestId('editor-expand-inspector-btn').click();

  await saveButton.click();
  await expect
    .poll(async () => (await getSaveTeamCalls(page)).length)
    .toBe(1);
  const saveCalls = await getSaveTeamCalls(page);
  const request = (
    saveCalls[0] as { request: { team_id: string; team: TeamDetailsLike } }
  ).request;
  const playerOne = request.team.players.find(
    (player) => player.number === 1,
  );
  for (const skillId of SKILL_IDS) {
    expect(playerOne?.static_attributes[skillId]).toBe(100);
  }
  await expect(saveButton).toBeDisabled();
});

test('mounts CodeMirror editors with line numbers and four semantic syntax colors for handlers and preamble', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  await openEditor(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );

  for (const handlerId of [
    'i_have_ball',
    'ball_is_free',
    'team_has_ball',
    'opponent_has_ball',
  ]) {
    const editor = codeEditor(page, `handler-textarea-${handlerId}`);
    await expect(editor).toBeVisible();
    await expect(editor.locator('.cm-editor')).toBeVisible();
    await expect(editor.locator('.cm-lineNumbers')).toBeVisible();
    await expect(editor.locator('.cm-lineNumbers')).toContainText('1');
  }

  const sample =
    'player_near_ball decision: pass_to teammate 7 because "open" distance(ball_position, A1) < 20.5 # note';
  await replaceEditorText(page, 'handler-textarea-i_have_ball', sample);
  await expectEditorText(page, 'handler-textarea-i_have_ball', sample);

  const tokenGroups = {
    keyword: ['decision'],
    stdlib: ['pass_to', 'distance', 'ball_position'],
    literal: ['A1', '"open"', '7'],
    comment: ['# note'],
  };
  const expectedTokens = [
    ...tokenGroups.keyword,
    ...tokenGroups.stdlib,
    ...tokenGroups.literal,
    ...tokenGroups.comment,
    'player_near_ball',
  ];
  await expect
    .poll(async () => {
      const spans = await codeEditor(page, 'handler-textarea-i_have_ball')
        .locator('.cm-line span')
        .evaluateAll((elements) =>
          elements.map((element) => ({
            text: element.textContent ?? '',
            color: getComputedStyle(element).color,
          })),
        );
      return expectedTokens.map(
        (token) => spans.find((span) => span.text === token)?.color ?? null,
      );
    })
    .not.toContain(null);
  const tokenColors = await codeEditor(page, 'handler-textarea-i_have_ball')
    .locator('.cm-line span')
    .evaluateAll((elements) =>
      elements.map((element) => ({
        text: element.textContent ?? '',
        color: getComputedStyle(element).color,
      })),
    );
  const colorOf = (token: string) =>
    tokenColors.find((span) => span.text === token)?.color;
  const groupColors = Object.values(tokenGroups).map((tokens) => {
    const colors = tokens.map(colorOf);
    expect(colors.every((color) => color === colors[0])).toBe(true);
    return colors[0]!;
  });
  expect(new Set(groupColors).size).toBe(4);
  expect(colorOf('player_near_ball')).not.toBeUndefined();
  expect(groupColors).not.toContain(colorOf('player_near_ball'));

  await page.getByTestId('code-tab-setpiece').click();
  for (const handlerId of [
    'i_have_set_piece',
    'team_has_set_piece',
    'opponent_has_set_piece',
  ]) {
    const editor = codeEditor(page, `handler-textarea-${handlerId}`);
    await expect(editor).toBeVisible();
    await expect(editor.locator('.cm-editor')).toBeVisible();
    await expect(editor.locator('.cm-lineNumbers')).toBeVisible();
  }

  await page.getByTestId('code-tab-preamble').click();
  const preamble = codeEditor(page, 'preamble-textarea');
  await expect(preamble).toBeVisible();
  await expect(preamble.locator('.cm-editor')).toBeVisible();
  await expect(preamble.locator('.cm-lineNumbers')).toBeVisible();
  await expect(preamble.locator('.cm-lineNumbers')).toContainText('1');
});

test('inserts four spaces on Tab and does not auto-close brackets or quotes in CodeMirror', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  await openEditor(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );

  await clearEditorText(page, 'handler-textarea-i_have_ball');
  await expectEditorText(page, 'handler-textarea-i_have_ball', '');
  await page.keyboard.press('Tab');
  await expectEditorText(page, 'handler-textarea-i_have_ball', '    ');

  await clearEditorText(page, 'handler-textarea-i_have_ball');
  await page.keyboard.type('(');
  await page.keyboard.type('[');
  await page.keyboard.type('"');
  await expectEditorText(page, 'handler-textarea-i_have_ball', '(["');
});

test('highlights the active line and matching brackets in CodeMirror', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  await openEditor(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );
  const editor = codeEditor(page, 'handler-textarea-i_have_ball');

  await clearEditorText(page, 'handler-textarea-i_have_ball');
  await page.keyboard.type('first');
  await page.keyboard.press('Enter');
  await page.keyboard.type('second');
  await expectEditorText(
    page,
    'handler-textarea-i_have_ball',
    'first\nsecond',
  );
  await expect(editor.locator('.cm-line.cm-activeLine')).toHaveText('second');
  await expect(
    editor.locator('.cm-lineNumbers .cm-activeLineGutter'),
  ).toHaveText('2');

  await page.keyboard.press('ArrowUp');
  await expect(editor.locator('.cm-line.cm-activeLine')).toHaveText('first');
  await expect(
    editor.locator('.cm-lineNumbers .cm-activeLineGutter'),
  ).toHaveText('1');

  await clearEditorText(page, 'handler-textarea-i_have_ball');
  await page.keyboard.type('()');
  await expectEditorText(page, 'handler-textarea-i_have_ball', '()');
  await expect
    .poll(() => editor.locator('.cm-matchingBracket').allTextContents())
    .toEqual(['(', ')']);

  await clearEditorText(page, 'handler-textarea-i_have_ball');
  await page.keyboard.type('[]');
  await expectEditorText(page, 'handler-textarea-i_have_ball', '[]');
  await expect
    .poll(() => editor.locator('.cm-matchingBracket').allTextContents())
    .toEqual(['[', ']']);
});

test('switching players resets CodeMirror undo history without leaking edits across players', async ({
  page,
}) => {
  const teamDetails = createMockTeamDetails('arsenal', 'Arsenal');
  const playerNine = teamDetails.players.find((player) => player.number === 9)!;
  playerNine.play_positions.basic = 'J30';
  playerNine.handlers.i_have_ball = 'decision: pass_to teammate 7';
  await mockTauriTeams(page, {
    teams,
    getTeam: [{ team: teamDetails }],
    checkTeam: [{ result: cleanCheckResult }],
  });
  await page.goto('/');
  await openEditor(page);
  await waitForPitchCanvas(page);
  await expect(page.getByTestId('editor-check-btn')).toHaveAttribute(
    'data-check-state',
    'ok',
  );

  await replaceEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: shoot_to_goal',
  );
  await expectEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: shoot_to_goal',
  );

  await clickPitchCell(page, { c: 10, r: 30 });
  await expect(page.getByTestId('tactical-pitch-canvas')).toHaveAttribute(
    'data-selected-player',
    '9',
  );
  await expectEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: pass_to teammate 7',
  );

  await codeEditorContent(page, 'handler-textarea-i_have_ball').click();
  await page.keyboard.press('ControlOrMeta+z');
  await expectEditorText(
    page,
    'handler-textarea-i_have_ball',
    'decision: pass_to teammate 7',
  );
});
