import { expect, test, type Page } from '@playwright/test';
import { messages } from '../src/i18n';
import {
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

async function openTeamSelect(page: Page) {
  await page.getByTestId('home-my-teams-btn').click();
  const dialog = page.getByTestId('team-select-dialog');
  await expect(dialog).toBeVisible();
  return dialog;
}

test('opens from Home with IDE-themed single-column layout', async ({ page }) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const dialog = await openTeamSelect(page);

  await expect(dialog).toHaveClass(/modal-ide/);
  await expect(dialog).not.toHaveClass(/modal-ucl/);
  await expect(dialog.getByRole('heading')).toHaveCount(0);
  await expect(dialog.locator('header, .modal-top, .modal-header')).toHaveCount(0);
  await expect(dialog.getByTestId('team-select-close-btn')).toBeVisible();
  await expect(dialog.getByTestId('team-select-label')).toHaveCount(0);
  await expect(dialog.getByTestId('team-select-confirm-btn')).toHaveText(
    messages.teamSelect.confirm,
  );
  await expect(dialog.getByTestId('team-select-confirm-btn')).toHaveClass(
    /btn-ide-primary/,
  );
  await expect(dialog.getByTestId('team-select-cancel-btn')).toHaveText(
    messages.teamSelect.cancel,
  );
  await expect(dialog.locator('input[type="text"]')).toHaveCount(1);
  await expect(
    dialog.locator('[data-testid$="-picker"]'),
  ).toHaveCount(1);
  await expect(
    dialog.getByTestId('team-select-list').getByRole('button'),
  ).toHaveCount(teams.length);

  const dialogStyles = await dialog.evaluate((element) => {
    const styles = window.getComputedStyle(element);
    return {
      borderTopColor: styles.borderTopColor,
      width: element.getBoundingClientRect().width,
    };
  });
  expect(dialogStyles.borderTopColor).toBe('rgb(16, 185, 129)');
  expect(dialogStyles.width).toBeLessThan(720);

  const confirmStyle = await dialog
    .getByTestId('team-select-confirm-btn')
    .evaluate((element) => {
      const styles = window.getComputedStyle(element);
      return {
        backgroundImage: styles.backgroundImage,
        borderColor: styles.borderColor,
        color: styles.color,
      };
    });
  expect(confirmStyle.backgroundImage).not.toBe('none');
  expect(confirmStyle.borderColor).toBe('rgb(52, 211, 153)');
  expect(confirmStyle.color).toBe('rgb(255, 255, 255)');

  const pickerBackground = await dialog
    .getByTestId('team-select-picker')
    .evaluate((element) => window.getComputedStyle(element).backgroundColor);
  expect(pickerBackground).toBe('rgba(0, 0, 0, 0)');

  const buttonTypography = await dialog.evaluate((element) => {
    const primary = window.getComputedStyle(
      element.querySelector(
        '[data-testid="team-select-confirm-btn"]',
      ) as HTMLElement,
    );
    const secondary = window.getComputedStyle(
      element.querySelector(
        '[data-testid="team-select-cancel-btn"]',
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

  const closeBox = await dialog
    .getByTestId('team-select-close-btn')
    .boundingBox();
  const searchBox = await dialog
    .getByTestId('team-select-search')
    .boundingBox();
  expect(closeBox).not.toBeNull();
  expect(searchBox).not.toBeNull();
  expect(closeBox!.y + closeBox!.height).toBeLessThanOrEqual(searchBox!.y);

  const confirmBox = await dialog
    .getByTestId('team-select-confirm-btn')
    .boundingBox();
  const cancelBox = await dialog
    .getByTestId('team-select-cancel-btn')
    .boundingBox();
  expect(confirmBox).not.toBeNull();
  expect(cancelBox).not.toBeNull();
  expect(confirmBox!.width).toBeGreaterThanOrEqual(210);
  expect(confirmBox!.x).toBeLessThan(cancelBox!.x);
});

test('keeps the list empty and confirm disabled while loading', async ({ page }) => {
  await mockTauriTeams(page, { teams, deferredListTeams: true });
  await page.goto('/');
  const dialog = await openTeamSelect(page);
  await expect.poll(() => isListTeamsPending(page)).toBe(true);

  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeDisabled();
  await expect(dialog.getByTestId('team-select-list')).toHaveText('');

  await releaseListTeams(page);
  await expect(
    dialog.getByTestId('team-select-list').getByRole('button', {
      name: 'Arsenal',
    }),
  ).toBeVisible();
  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeEnabled();
});

test('filters teams and follows selection to the first visible match', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const dialog = await openTeamSelect(page);
  const list = dialog.getByTestId('team-select-list');
  const search = dialog.getByTestId('team-select-search');

  await expect(list.getByRole('button', { name: 'Arsenal' })).toHaveClass(
    /selected/,
  );

  await search.fill('Chel');
  await expect(list.getByRole('button')).toHaveCount(1);
  await expect(list.getByRole('button', { name: 'Chelsea' })).toHaveClass(
    /selected/,
  );
  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeEnabled();

  await search.fill('No such team');
  await expect(list.getByText(messages.teamSelect.noSearchResults)).toBeVisible();
  await expect(list.getByRole('button')).toHaveCount(0);
  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeDisabled();

  await search.fill('');
  await expect(list.getByRole('button')).toHaveCount(teams.length);
  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeEnabled();
});

test('confirming via button, double-click, and Enter navigates to the Team Editor', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');

  const confirmViaButton = async (expectedName: string) => {
    const dialog = await openTeamSelect(page);
    await expect(dialog.getByTestId('team-select-confirm-btn')).toBeEnabled();
    await dialog.getByTestId('team-select-confirm-btn').click();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByTestId('editor-screen')).toBeVisible();
    await expect(page.getByTestId('editor-team-name')).toHaveText(expectedName);
    await page.getByTestId('editor-back-btn').click();
    await expect(page.getByTestId('editor-screen')).toHaveCount(0);
    await expect(
      page.getByRole('heading', { name: 'Football::Code' }),
    ).toBeVisible();
  };

  const confirmViaDoubleClick = async (name: string) => {
    const dialog = await openTeamSelect(page);
    const list = dialog.getByTestId('team-select-list');
    await expect(list.getByRole('button', { name })).toBeVisible();
    await list.getByRole('button', { name }).dblclick();
    await expect(dialog).toHaveCount(0);
    await expect(page.getByTestId('editor-screen')).toBeVisible();
    await expect(page.getByTestId('editor-team-name')).toHaveText(name);
    await page.getByTestId('editor-back-btn').click();
    await expect(
      page.getByRole('heading', { name: 'Football::Code' }),
    ).toBeVisible();
  };

  const confirmViaEnter = async (name: string) => {
    const dialog = await openTeamSelect(page);
    const list = dialog.getByTestId('team-select-list');
    const search = dialog.getByTestId('team-select-search');
    await expect(list.getByRole('button', { name })).toBeVisible();
    await list.getByRole('button', { name }).click();
    await search.focus();
    await search.press('Enter');
    await expect(dialog).toHaveCount(0);
    await expect(page.getByTestId('editor-screen')).toBeVisible();
    await expect(page.getByTestId('editor-team-name')).toHaveText(name);
    await page.getByTestId('editor-back-btn').click();
    await expect(
      page.getByRole('heading', { name: 'Football::Code' }),
    ).toBeVisible();
  };

  await confirmViaButton('Arsenal');
  await confirmViaDoubleClick('Chelsea');
  await confirmViaEnter('Liverpool');
});

test('shows empty state when backend returns no teams', async ({ page }) => {
  await mockTauriTeams(page, { teams: [] });
  await page.goto('/');
  const dialog = await openTeamSelect(page);

  await expect(dialog.getByTestId('team-select-list')).toHaveText(
    messages.teamSelect.noTeams,
  );
  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeDisabled();
});

test('shows localized error state when backend fails', async ({ page }) => {
  await mockTauriTeams(page, {
    error: { code: 'STORAGE_ERROR', message: 'disk full' },
  });
  await page.goto('/');
  const dialog = await openTeamSelect(page);

  await expect(dialog.getByTestId('team-select-error')).toHaveText(
    messages.teamSelect.errors.STORAGE_ERROR,
  );
  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeDisabled();
});

test('shows fallback error for unknown code', async ({ page }) => {
  await mockTauriTeams(page, {
    error: { code: 'BRAND_NEW_CODE', message: 'unexpected' },
  });
  await page.goto('/');
  const dialog = await openTeamSelect(page);

  await expect(dialog.getByTestId('team-select-error')).toHaveText(
    messages.teamSelect.errors.unknown,
  );
  await expect(dialog.getByTestId('team-select-confirm-btn')).toBeDisabled();
});

test('closes via cancel, close button, Escape, and backdrop with focus return', async ({
  page,
}) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const myTeamsButton = page.getByTestId('home-my-teams-btn');

  const closeActions: Array<() => Promise<void>> = [
    async () => {
      await page.getByTestId('team-select-cancel-btn').click();
    },
    async () => {
      await page.getByTestId('team-select-close-btn').click();
    },
    async () => {
      await page.keyboard.press('Escape');
    },
    async () => {
      await page
        .getByTestId('team-select-backdrop')
        .click({ position: { x: 5, y: 5 } });
    },
  ];

  for (const close of closeActions) {
    await myTeamsButton.click();
    const dialog = page.getByTestId('team-select-dialog');
    await expect(dialog).toBeVisible();
    await expect(
      dialog.getByTestId('team-select-list').getByRole('button', {
        name: 'Arsenal',
      }),
    ).toBeVisible();

    await close();
    await expect(dialog).toHaveCount(0);
    await expect(myTeamsButton).toBeFocused();
  }
});

test('resets search and refetches teams on reopen', async ({ page }) => {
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

  const dialog = await openTeamSelect(page);
  const search = dialog.getByTestId('team-select-search');
  await search.fill('Liv');
  await expect(dialog.getByTestId('team-select-list').getByRole('button')).toHaveCount(
    1,
  );

  await page.getByTestId('team-select-cancel-btn').click();
  await expect(dialog).toHaveCount(0);

  const reopened = await openTeamSelect(page);
  await expect(reopened.getByTestId('team-select-search')).toHaveValue('');
  await expect(
    reopened.getByTestId('team-select-list').getByRole('button'),
  ).toHaveCount(teams.length);

  const listTeamsCalls = await page.evaluate(
    () => (window as unknown as { __listTeamsCalls: number }).__listTeamsCalls,
  );
  expect(listTeamsCalls).toBe(2);
});
