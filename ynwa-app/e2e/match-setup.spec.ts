import { expect, test, type Page } from '@playwright/test';
import { messages } from '../src/i18n';
import {
  createMockReplay,
  getRunMatchCalls,
  isListTeamsPending,
  mockTauriTeams,
  releaseListTeams,
  type MockTeam,
} from './tauri-mock';

const teams: MockTeam[] = [
  { team_id: 'arsenal', display_name: 'Arsenal' },
  { team_id: 'chelsea', display_name: 'Chelsea' },
  { team_id: 'liverpool', display_name: 'Liverpool' },
];

async function openMatchSetup(page: Page) {
  await page.getByTestId('home-match-btn').click();
  const dialog = page.getByTestId('match-setup-dialog');
  await expect(dialog).toBeVisible();
  return dialog;
}

test('opens from Home with required layout', async ({ page }) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(dialog.getByRole('heading')).toHaveCount(0);
  await expect(dialog.locator('header, .modal-top, .modal-header')).toHaveCount(0);
  await expect(dialog.getByTestId('match-setup-close-btn')).toBeVisible();
  await expect(dialog.getByTestId('home-label')).toHaveText(messages.matchSetup.homeLabel);
  await expect(dialog.getByTestId('away-label')).toHaveText(messages.matchSetup.awayLabel);
  await expect(dialog.getByTestId('match-setup-start-btn')).toBeVisible();
  await expect(dialog.getByTestId('match-setup-cancel-btn')).toBeVisible();

  const homePicker = page.getByTestId('home-picker');
  const awayPicker = page.getByTestId('away-picker');
  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toBeVisible();
  await expect(awayPicker.getByRole('button', { name: 'Chelsea' })).toBeVisible();

  const homeLabelBox = await dialog.getByTestId('home-label').boundingBox();
  const awayLabelBox = await dialog.getByTestId('away-label').boundingBox();
  const homeBox = await homePicker.boundingBox();
  const awayBox = await awayPicker.boundingBox();
  const swapBox = await dialog.getByTestId('match-setup-swap-btn').boundingBox();
  const startBox = await dialog.getByTestId('match-setup-start-btn').boundingBox();
  const cancelBox = await dialog.getByTestId('match-setup-cancel-btn').boundingBox();

  for (const box of [
    homeLabelBox,
    awayLabelBox,
    homeBox,
    awayBox,
    swapBox,
    startBox,
    cancelBox,
  ]) {
    expect(box).not.toBeNull();
  }
  expect(homeLabelBox!.x).toBeLessThan(awayLabelBox!.x);
  expect(homeBox!.x).toBeLessThan(swapBox!.x);
  expect(swapBox!.x).toBeLessThan(awayBox!.x);

  const homeRight = homeBox!.x + homeBox!.width;
  const swapCenter = swapBox!.x + swapBox!.width / 2;
  const betweenCenter = (homeRight + awayBox!.x) / 2;
  expect(Math.abs(swapCenter - betweenCenter)).toBeLessThan(5);
  expect(startBox!.x).toBeLessThan(cancelBox!.x);

  const pickerBackground = await homePicker.evaluate(
    (element) => window.getComputedStyle(element).backgroundColor,
  );
  expect(pickerBackground).toBe('rgba(0, 0, 0, 0)');

  const buttonTypography = await dialog.evaluate((element) => {
    const primary = window.getComputedStyle(
      element.querySelector(
        '[data-testid="match-setup-start-btn"]',
      ) as HTMLElement,
    );
    const secondary = window.getComputedStyle(
      element.querySelector(
        '[data-testid="match-setup-cancel-btn"]',
      ) as HTMLElement,
    );
    return {
      primaryFamily: primary.fontFamily,
      secondaryFamily: secondary.fontFamily,
      primaryWeight: primary.fontWeight,
      secondaryWeight: secondary.fontWeight,
    };
  });
  expect(buttonTypography.primaryFamily).toBe(
    buttonTypography.secondaryFamily,
  );
  expect(buttonTypography.primaryWeight).toBe('600');
  expect(buttonTypography.secondaryWeight).toBe('400');
});

test('keeps lists empty and start disabled while loading', async ({ page }) => {
  await mockTauriTeams(page, { teams, deferredListTeams: true });
  await page.goto('/');
  const dialog = await openMatchSetup(page);
  await expect.poll(() => isListTeamsPending(page)).toBe(true);

  await expect(dialog.getByTestId('match-setup-start-btn')).toBeDisabled();
  await expect(dialog.getByTestId('home-list')).toHaveText('');
  await expect(dialog.getByTestId('away-list')).toHaveText('');

  await releaseListTeams(page);
  await expect(
    page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' }),
  ).toBeVisible();
  await expect(dialog.getByTestId('match-setup-start-btn')).toBeEnabled();
});

test('filters independently, selects teams, allows mirror, swaps, and start navigates to the Match screen', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams,
    runMatch: { replay: createMockReplay(1500) },
  });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  const homePicker = page.getByTestId('home-picker');
  const awayPicker = page.getByTestId('away-picker');

  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toHaveClass(
    /selected/,
  );
  await expect(awayPicker.getByRole('button', { name: 'Chelsea' })).toHaveClass(
    /selected/,
  );

  await page.getByTestId('home-search').fill('Liver');
  await expect(homePicker.getByRole('button', { name: 'Liverpool' })).toBeVisible();
  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toHaveCount(0);
  await expect(awayPicker.getByRole('button', { name: 'Arsenal' })).toBeVisible();

  await homePicker.getByRole('button', { name: 'Liverpool' }).click();
  await awayPicker.getByRole('button', { name: 'Liverpool' }).click();
  await expect(homePicker.getByRole('button', { name: 'Liverpool' })).toHaveClass(
    /selected/,
  );
  await expect(awayPicker.getByRole('button', { name: 'Liverpool' })).toHaveClass(
    /selected/,
  );
  await expect(dialog.getByTestId('match-setup-start-btn')).toBeEnabled();

  await page.getByTestId('away-search').fill('Arsenal');
  await awayPicker.getByRole('button', { name: 'Arsenal' }).click();
  await page.getByTestId('away-search').fill('');
  await page.getByTestId('home-search').fill('');
  await dialog.getByTestId('match-setup-swap-btn').click();

  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toHaveClass(
    /selected/,
  );
  await expect(awayPicker.getByRole('button', { name: 'Liverpool' })).toHaveClass(
    /selected/,
  );

  await dialog.getByTestId('match-setup-start-btn').click();
  await expect(page.getByTestId('match-screen')).toBeVisible();
  await expect(dialog).toHaveCount(0);
  await expect.poll(() => getRunMatchCalls(page)).toEqual([
    {
      request: { team_a_id: 'arsenal', team_b_id: 'liverpool' },
    },
  ]);
});

test('shows empty state when backend returns no teams', async ({ page }) => {
  await mockTauriTeams(page, { teams: [] });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(dialog.getByTestId('home-list')).toHaveText(messages.matchSetup.noTeams);
  await expect(dialog.getByTestId('away-list')).toHaveText(messages.matchSetup.noTeams);
  await expect(dialog.getByTestId('match-setup-start-btn')).toBeDisabled();
});

test('shows localized error state when backend fails', async ({ page }) => {
  await mockTauriTeams(page, {
    error: { code: 'STORAGE_ERROR', message: 'disk full' },
  });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(dialog.getByTestId('match-setup-error')).toHaveText(
    messages.matchSetup.errors.STORAGE_ERROR,
  );
  await expect(dialog.getByTestId('match-setup-start-btn')).toBeDisabled();
});

test('shows fallback error for unknown code', async ({ page }) => {
  await mockTauriTeams(page, {
    error: { code: 'BRAND_NEW_CODE', message: 'unexpected' },
  });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(dialog.getByTestId('match-setup-error')).toHaveText(
    messages.matchSetup.errors.unknown,
  );
  await expect(dialog.getByTestId('match-setup-start-btn')).toBeDisabled();
});

test('closes via cancel, close button, Escape, and backdrop with focus return', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const matchButton = page.getByTestId('home-match-btn');

  const closeActions: Array<() => Promise<void>> = [
    async () => {
      await page.getByTestId('match-setup-cancel-btn').click();
    },
    async () => {
      await page.getByTestId('match-setup-close-btn').click();
    },
    async () => {
      await page.keyboard.press('Escape');
    },
    async () => {
      await page
        .getByTestId('match-setup-backdrop')
        .click({ position: { x: 5, y: 5 } });
    },
  ];

  for (const close of closeActions) {
    await matchButton.click();
    const dialog = page.getByTestId('match-setup-dialog');
    await expect(dialog).toBeVisible();
    await expect(
      page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' }),
    ).toBeVisible();

    await close();
    await expect(dialog).toHaveCount(0);
    await expect(matchButton).toBeFocused();
  }
});

test('refetches teams when modal is reopened', async ({ page }) => {
  await mockTauriTeams(page, { teams });

  await page.goto('/');
  await page.evaluate(() => {
    const internals = (
      window as unknown as {
        __TAURI_INTERNALS__: { invoke: (cmd: string) => Promise<unknown> };
      }
    ).__TAURI_INTERNALS__;
    const originalInvoke = internals.invoke;
    (window as unknown as { __listTeamsCalls: number }).__listTeamsCalls = 0;
    internals.invoke = async (cmd: string) => {
      if (cmd === 'list_teams') {
        (window as unknown as { __listTeamsCalls: number }).__listTeamsCalls += 1;
      }
      return originalInvoke(cmd);
    };
  });

  await openMatchSetup(page);
  await expect(
    page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' }),
  ).toBeVisible();
  await page.getByTestId('match-setup-cancel-btn').click();

  await openMatchSetup(page);
  await expect(
    page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' }),
  ).toBeVisible();

  const listTeamsCalls = await page.evaluate(
    () => (window as unknown as { __listTeamsCalls: number }).__listTeamsCalls,
  );
  expect(listTeamsCalls).toBe(2);
});
