import { expect, test, type Page } from '@playwright/test';
import { messages } from '../src/i18n';
import {
  createMockReplay,
  getRunMatchCalls,
  isRunMatchPending,
  mockTauriTeams,
  releaseRunMatch,
  type MockApiError,
  type MockReplayResponse,
  type MockTeam,
} from './tauri-mock';

const teams: MockTeam[] = [
  { team_id: 'arsenal', display_name: 'Arsenal' },
  { team_id: 'chelsea', display_name: 'Chelsea' },
];

async function startMatch(page: Page) {
  await page.getByTestId('home-match-btn').click();
  const dialog = page.getByTestId('match-setup-dialog');
  await expect(dialog).toBeVisible();
  await expect(
    dialog.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' }),
  ).toBeVisible();
  await dialog.getByTestId('match-setup-start-btn').click();
  await expect(page.getByTestId('match-screen')).toBeVisible();
}

async function expectHome(page: Page) {
  await expect(
    page.getByRole('heading', { name: 'Football::Code' }),
  ).toBeVisible();
  await expect(page.getByTestId('match-screen')).toHaveCount(0);
}

function deferredRunMatch(
  replay = createMockReplay(1500),
): MockReplayResponse {
  return { replay, deferred: true };
}

function deferredRunMatchError(error: MockApiError): MockReplayResponse {
  return { error, deferred: true };
}

test('plays a full match from loading through pause, live score, full time, and replay', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: [deferredRunMatch()],
  });
  await page.goto('/');
  await startMatch(page);
  await expect.poll(() => isRunMatchPending(page, 0)).toBe(true);

  const playButton = page.getByTestId('match-play-btn');
  await expect(playButton).toBeDisabled();
  await expect(playButton).toHaveText(messages.match.preparing);

  const canvas = page.getByTestId('match-pitch-canvas');
  await expect(canvas).toBeVisible();
  const initialBox = await canvas.boundingBox();
  expect(initialBox).not.toBeNull();
  expect(initialBox!.width).toBeGreaterThan(0);
  expect(initialBox!.height).toBeGreaterThan(0);

  await releaseRunMatch(page, 0);
  await expect(playButton).toBeEnabled();
  await expect(playButton).toHaveText(messages.match.pause);
  await expect(page.getByTestId('match-clock')).toHaveText('00:00');
  await expect(page.getByTestId('match-score')).toHaveText('0 : 0');

  const fontStyles = await page.evaluate(() => {
    const ids = [
      'match-play-btn',
      'match-exit-btn',
      'match-clock',
      'match-score',
    ];
    return ids.map((id) => {
      const element = document.querySelector(
        `[data-testid="${id}"]`,
      ) as HTMLElement;
      const style = getComputedStyle(element);
      return {
        fontFamily: style.fontFamily,
        fontSize: style.fontSize,
        fontWeight: style.fontWeight,
      };
    });
  });
  for (const style of fontStyles.slice(1)) {
    expect(style).toEqual(fontStyles[0]);
  }

  const hasDrawnPixels = await canvas.evaluate((element) => {
    const elementCanvas = element as HTMLCanvasElement;
    const ctx = elementCanvas.getContext('2d');
    if (!ctx) {
      return false;
    }
    const { data } = ctx.getImageData(
      0,
      0,
      Math.min(64, elementCanvas.width),
      Math.min(64, elementCanvas.height),
    );
    return Array.from(data).some((value) => value !== 0);
  });
  expect(hasDrawnPixels).toBe(true);

  await expect
    .poll(async () =>
      Number(
        await page.getByTestId('match-progress').getAttribute('aria-valuenow'),
      ),
    )
    .toBeGreaterThan(0);

  await page.keyboard.press('Space');
  await expect(playButton).toHaveText(messages.match.resume);
  await page.keyboard.press('Space');
  await expect(playButton).toHaveText(messages.match.pause);

  await expect(page.getByTestId('match-score')).toHaveText('1 : 2', {
    timeout: 5000,
  });
  const badge = page.getByTestId('match-fulltime-badge');
  await expect(badge).toBeVisible({ timeout: 5000 });
  await expect(badge).toHaveText(messages.match.fullTime);
  await expect(playButton).toHaveText(messages.match.replay);
  await expect(page.getByTestId('match-clock')).toHaveText('00:01');

  const scoreboardBox = await page
    .getByTestId('match-scoreboard')
    .boundingBox();
  const badgeBox = await badge.boundingBox();
  const leftBox = await page.getByTestId('match-toolbar-left').boundingBox();
  expect(scoreboardBox).not.toBeNull();
  expect(badgeBox).not.toBeNull();
  expect(leftBox).not.toBeNull();
  expect(badgeBox!.x).toBeGreaterThan(scoreboardBox!.x);
  expect(badgeBox!.x).toBeGreaterThanOrEqual(scoreboardBox!.x);
  expect(badgeBox!.y).toBeGreaterThanOrEqual(leftBox!.y);
  expect(badgeBox!.y + badgeBox!.height).toBeLessThanOrEqual(
    leftBox!.y + leftBox!.height + 1,
  );

  await page.getByTestId('match-exit-btn').click();
  const exitDialog = page.getByTestId('match-exit-dialog');
  await expect(exitDialog).toContainText(
    messages.match.exitConfirmFinishedMessage,
  );
  await expect(exitDialog).not.toContainText(messages.match.exitConfirmMessage);
  await page.getByTestId('match-exit-cancel-btn').click();
  await expect(exitDialog).toHaveCount(0);

  await playButton.click();
  await expect(playButton).toHaveText(messages.match.pause);
  await expect(page.getByTestId('match-clock')).toHaveText('00:00');
  await expect(page.getByTestId('match-score')).toHaveText('0 : 0');
  await expect(badge).toHaveCount(0);
});

test('pauses at a goal, finishes with a win reaction, and cancels the reaction on immediate replay restart', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: [{ replay: createMockReplay(2000) }],
  });
  await page.goto('/');
  await startMatch(page);

  const playButton = page.getByTestId('match-play-btn');
  const progress = page.getByTestId('match-progress');
  await expect(playButton).toHaveText(messages.match.pause);

  await expect(page.getByTestId('match-score')).toHaveText('1 : 2', {
    timeout: 5000,
  });
  await expect(progress).toHaveAttribute('aria-valuenow', '1000');
  await expect(page.getByTestId('match-clock')).toHaveText('00:01');
  await expect(
    page.getByTestId('match-toolbar').getByRole('button'),
  ).toHaveCount(1);
  await expect(page.getByTestId('match-fulltime-badge')).toHaveCount(0);

  await expect
    .poll(async () => Number(await progress.getAttribute('aria-valuenow')))
    .toBeGreaterThan(1000);

  const badge = page.getByTestId('match-fulltime-badge');
  await expect(badge).toBeVisible({ timeout: 5000 });
  await expect(playButton).toHaveText(messages.match.replay);
  await expect(page.getByTestId('match-clock')).toHaveText('00:02');

  await playButton.click();
  await expect(playButton).toHaveText(messages.match.pause);
  await expect(page.getByTestId('match-clock')).toHaveText('00:00');
  await expect(page.getByTestId('match-score')).toHaveText('0 : 0');
  await expect(badge).toHaveCount(0);

  await expect(page.getByTestId('match-score')).toHaveText('1 : 2', {
    timeout: 5000,
  });
  await expect(progress).toHaveAttribute('aria-valuenow', '1000');
});

test('shows styled error modal, dismisses it, and retries via Start', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: [
      { error: { code: 'SIMULATION_ERROR', message: 'broken team' } },
      deferredRunMatch(createMockReplay(10000)),
    ],
  });
  await page.goto('/');
  await startMatch(page);

  const errorDialog = page.getByTestId('match-error-dialog');
  await expect(errorDialog).toBeVisible();
  await expect(page.getByTestId('match-error-message')).toHaveText(
    messages.match.errors.SIMULATION_ERROR,
  );

  await page.getByTestId('match-error-close-btn').click();
  await expect(errorDialog).toHaveCount(0);
  await expect(page.getByTestId('match-screen')).toBeVisible();

  const playButton = page.getByTestId('match-play-btn');
  await expect(playButton).toBeEnabled();
  await expect(playButton).toHaveText(messages.match.start);

  await playButton.click();
  await expect.poll(() => isRunMatchPending(page, 1)).toBe(true);
  await expect(playButton).toBeDisabled();
  await expect(playButton).toHaveText(messages.match.preparing);
  await releaseRunMatch(page, 1);
  await expect(playButton).toBeEnabled();
  await expect(playButton).toHaveText(messages.match.pause);
});

test('exit confirmation cancel keeps the in-flight load and confirm returns Home', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: [deferredRunMatch(createMockReplay(10000))],
  });
  await page.goto('/');
  await startMatch(page);
  await expect.poll(() => isRunMatchPending(page, 0)).toBe(true);

  const playButton = page.getByTestId('match-play-btn');
  await expect(playButton).toBeDisabled();

  await page.getByTestId('match-exit-btn').click();
  await expect(page.getByTestId('match-exit-dialog')).toBeVisible();
  await page.getByTestId('match-exit-cancel-btn').click();
  await expect(page.getByTestId('match-exit-dialog')).toHaveCount(0);
  await expect(playButton).toBeDisabled();
  await expect(playButton).toHaveText(messages.match.preparing);

  await releaseRunMatch(page, 0);
  await expect(playButton).toBeEnabled();
  await expect(playButton).toHaveText(messages.match.pause);

  await page.getByTestId('match-exit-btn').click();
  await page.getByTestId('match-exit-confirm-btn').click();
  await expectHome(page);
});

test('confirming exit mid-load discards late resolve and late reject responses', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: [
      deferredRunMatch(),
      deferredRunMatchError({
        code: 'SIMULATION_ERROR',
        message: 'late failure',
      }),
    ],
  });
  await page.goto('/');

  await startMatch(page);
  await expect.poll(() => isRunMatchPending(page, 0)).toBe(true);
  await page.getByTestId('match-exit-btn').click();
  await page.getByTestId('match-exit-confirm-btn').click();
  await expectHome(page);
  await releaseRunMatch(page, 0);
  await expectHome(page);
  await expect(page.getByTestId('match-error-dialog')).toHaveCount(0);

  await startMatch(page);
  await expect.poll(() => isRunMatchPending(page, 1)).toBe(true);
  await page.getByTestId('match-exit-btn').click();
  await page.getByTestId('match-exit-confirm-btn').click();
  await expectHome(page);
  await releaseRunMatch(page, 1);
  await expectHome(page);
  await expect(page.getByTestId('match-error-dialog')).toHaveCount(0);
});

test('mid-load exit followed by starting a second match ignores the stale first response', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: [
      deferredRunMatch(createMockReplay(10000)),
      deferredRunMatch(createMockReplay(10000)),
    ],
  });
  await page.goto('/');

  await startMatch(page);
  await expect.poll(() => isRunMatchPending(page, 0)).toBe(true);
  await page.getByTestId('match-exit-btn').click();
  await page.getByTestId('match-exit-confirm-btn').click();
  await expectHome(page);

  await startMatch(page);
  await expect.poll(() => isRunMatchPending(page, 1)).toBe(true);
  const playButton = page.getByTestId('match-play-btn');
  await expect(playButton).toBeDisabled();

  await releaseRunMatch(page, 1);
  await expect(playButton).toBeEnabled();
  await expect(playButton).toHaveText(messages.match.pause);

  await releaseRunMatch(page, 0);
  await expect(page.getByTestId('match-screen')).toBeVisible();
  await expect(playButton).toBeEnabled();
  await expect(playButton).toHaveText(messages.match.pause);
  await expect(page.getByTestId('match-error-dialog')).toHaveCount(0);
});

test('pitch fills middle height while right panel collapses before pitch shrinks', async ({
  page,
}) => {
  await page.setViewportSize({ width: 1280, height: 720 });
  await mockTauriTeams(page, {
    teams,
    runMatch: [{ replay: createMockReplay(1500) }],
  });
  await page.goto('/');
  await startMatch(page);
  await expect(page.getByTestId('match-play-btn')).toBeEnabled();

  const main = page.getByTestId('match-main');
  const canvas = page.getByTestId('match-pitch-canvas');
  const sidebar = page.getByTestId('match-sidebar');

  const mainBox = await main.boundingBox();
  const wideCanvasBox = await canvas.boundingBox();
  const wideSidebarBox = await sidebar.boundingBox();
  expect(mainBox).not.toBeNull();
  expect(wideCanvasBox).not.toBeNull();
  expect(wideSidebarBox).not.toBeNull();
  expect(Math.abs(wideCanvasBox!.height - mainBox!.height)).toBeLessThan(1.5);
  expect(wideSidebarBox!.width).toBeGreaterThan(10);

  await page.setViewportSize({ width: 900, height: 720 });
  await expect
    .poll(async () => (await sidebar.boundingBox())?.width ?? -1)
    .toBeLessThan(0.5);

  const narrowMainBox = await main.boundingBox();
  const narrowCanvasBox = await canvas.boundingBox();
  const narrowSidebarBox = await sidebar.boundingBox();
  expect(narrowMainBox).not.toBeNull();
  expect(narrowCanvasBox).not.toBeNull();
  expect(narrowSidebarBox).not.toBeNull();
  expect(narrowSidebarBox!.width).toBeLessThan(0.5);
  expect(narrowCanvasBox!.width).toBeLessThanOrEqual(narrowMainBox!.width + 0.5);
  expect(narrowCanvasBox!.height).toBeLessThan(narrowMainBox!.height - 10);
  expect(narrowCanvasBox!.width / narrowCanvasBox!.height).toBeCloseTo(
    wideCanvasBox!.width / wideCanvasBox!.height,
    1,
  );
  const viewportWidth = await page.evaluate(() => window.innerWidth);
  expect(narrowCanvasBox!.x + narrowCanvasBox!.width).toBeLessThanOrEqual(
    viewportWidth + 0.5,
  );
});


test('toggles pitch cues while playing and paused without re-running simulation', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: [{ replay: createMockReplay(10000) }],
  });
  await page.goto('/');
  await startMatch(page);

  const controls = page.getByTestId('match-controls');
  const toggle = controls.getByTestId('match-cues-toggle');
  await expect(toggle).toBeVisible();
  await expect(toggle).not.toBeChecked();
  await expect(controls.getByRole('checkbox')).toHaveCount(1);

  const playButton = page.getByTestId('match-play-btn');
  await expect(playButton).toHaveText(messages.match.pause);
  const progress = page.getByTestId('match-progress');
  await expect
    .poll(async () =>
      Number(await progress.getAttribute('aria-valuenow')),
    )
    .toBeGreaterThan(0);

  await toggle.check();
  await expect(toggle).toBeChecked();

  await playButton.click();
  await expect(playButton).toHaveText(messages.match.resume);
  const pausedAt = await progress.getAttribute('aria-valuenow');
  const pausedClock = await page.getByTestId('match-clock').textContent();

  await toggle.uncheck();
  await expect(toggle).not.toBeChecked();
  await toggle.check();
  await expect(toggle).toBeChecked();

  await expect(progress).toHaveAttribute('aria-valuenow', pausedAt!);
  await expect(page.getByTestId('match-clock')).toHaveText(pausedClock!);
  expect(await getRunMatchCalls(page)).toHaveLength(1);
});
