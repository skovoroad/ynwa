import { expect, test, type Page } from '@playwright/test';
import { messages } from '../src/i18n';
import {
  createMockTeamDetails,
  getCheckTeamCalls,
  getGetTeamCalls,
  isCheckTeamPending,
  isGetTeamPending,
  mockTauriTeams,
  releaseCheckTeam,
  releaseGetTeam,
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
