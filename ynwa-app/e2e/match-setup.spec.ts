import { expect, test, type Page } from '@playwright/test';
import { mockTauriTeams, type MockTeam } from './tauri-mock';

const teams: MockTeam[] = [
  { team_id: 'arsenal', display_name: 'Arsenal' },
  { team_id: 'chelsea', display_name: 'Chelsea' },
  { team_id: 'liverpool', display_name: 'Liverpool' },
];

async function openMatchSetup(page: Page) {
  await page.getByRole('button', { name: 'Матч' }).click();
  const dialog = page.getByRole('dialog', { name: 'Настройка матча' });
  await expect(dialog).toBeVisible();
  return dialog;
}

test('opens from Home with required layout', async ({ page }) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(page.getByRole('heading', { name: 'Настройка матча' })).toHaveCount(0);
  await expect(dialog.getByRole('button', { name: 'Закрыть' })).toBeVisible();
  await expect(dialog.getByText('Хозяева')).toBeVisible();
  await expect(dialog.getByText('Гости')).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Начать матч' })).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Отмена' })).toBeVisible();

  const homePicker = page.getByTestId('home-picker');
  const awayPicker = page.getByTestId('away-picker');
  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toBeVisible();
  await expect(awayPicker.getByRole('button', { name: 'Chelsea' })).toBeVisible();

  const homeLabelBox = await dialog.getByText('Хозяева').boundingBox();
  const awayLabelBox = await dialog.getByText('Гости').boundingBox();
  const homeBox = await homePicker.boundingBox();
  const awayBox = await awayPicker.boundingBox();
  const swapBox = await dialog
    .getByRole('button', { name: 'Поменять стороны' })
    .boundingBox();
  const startBox = await dialog
    .getByRole('button', { name: 'Начать матч' })
    .boundingBox();
  const cancelBox = await dialog.getByRole('button', { name: 'Отмена' }).boundingBox();

  for (const box of [homeLabelBox, awayLabelBox, homeBox, awayBox, swapBox, startBox, cancelBox]) {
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
});

test('filters independently, selects teams, allows mirror, swaps, and start is a no-op', async ({ page }) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  const homePicker = page.getByTestId('home-picker');
  const awayPicker = page.getByTestId('away-picker');

  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toHaveClass(/selected/);
  await expect(awayPicker.getByRole('button', { name: 'Chelsea' })).toHaveClass(/selected/);

  await page.getByLabel('Поиск команды среди хозяев').fill('Liver');
  await expect(homePicker.getByRole('button', { name: 'Liverpool' })).toBeVisible();
  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toHaveCount(0);
  await expect(awayPicker.getByRole('button', { name: 'Arsenal' })).toBeVisible();

  await homePicker.getByRole('button', { name: 'Liverpool' }).click();
  await awayPicker.getByRole('button', { name: 'Liverpool' }).click();
  await expect(homePicker.getByRole('button', { name: 'Liverpool' })).toHaveClass(/selected/);
  await expect(awayPicker.getByRole('button', { name: 'Liverpool' })).toHaveClass(/selected/);
  await expect(dialog.getByRole('button', { name: 'Начать матч' })).toBeEnabled();

  await page.getByLabel('Поиск команды среди гостей').fill('Arsenal');
  await awayPicker.getByRole('button', { name: 'Arsenal' }).click();
  await page.getByLabel('Поиск команды среди гостей').fill('');
  await page.getByLabel('Поиск команды среди хозяев').fill('');
  await dialog.getByRole('button', { name: 'Поменять стороны' }).click();

  await expect(homePicker.getByRole('button', { name: 'Arsenal' })).toHaveClass(/selected/);
  await expect(awayPicker.getByRole('button', { name: 'Liverpool' })).toHaveClass(/selected/);

  await dialog.getByRole('button', { name: 'Начать матч' }).click();
  await expect(dialog).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Football::Code' })).toBeVisible();
});

test('shows empty state when backend returns no teams', async ({ page }) => {
  await mockTauriTeams(page, { teams: [] });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(dialog.getByText('Нет доступных команд').first()).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Начать матч' })).toBeDisabled();
});

test('shows loading state while list_teams is pending', async ({ page }) => {
  await mockTauriTeams(page, { teams, delayMs: 800 });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  const start = dialog.getByRole('button', { name: 'Начать матч' });
  await expect(start).toBeDisabled();
  await expect(dialog.getByText('Нет доступных команд')).toHaveCount(0);
  await expect(
    dialog.locator('.spinner, [role="progressbar"], [aria-busy="true"]'),
  ).toHaveCount(0);
  await expect(
    page.getByTestId('home-picker').getByRole('button'),
  ).toHaveCount(0);

  await expect(
    page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' }),
  ).toBeVisible();
  await expect(start).toBeEnabled();
});

test('shows localized error state when backend fails', async ({ page }) => {
  await mockTauriTeams(page, {
    error: { code: 'STORAGE_ERROR', message: 'disk full' },
  });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(
    dialog.getByText('Не удалось загрузить команды: ошибка хранилища.'),
  ).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Начать матч' })).toBeDisabled();
});

test('shows fallback error for unknown code', async ({ page }) => {
  await mockTauriTeams(page, {
    error: { code: 'BRAND_NEW_CODE', message: 'unexpected' },
  });
  await page.goto('/');
  const dialog = await openMatchSetup(page);

  await expect(
    dialog.getByText('Не удалось загрузить команды. Попробуйте снова.'),
  ).toBeVisible();
  await expect(dialog.getByRole('button', { name: 'Начать матч' })).toBeDisabled();
});

test('closes via cancel, close button, Escape, and backdrop with focus return', async ({ page }) => {
  await mockTauriTeams(page, { teams });
  await page.goto('/');
  const matchButton = page.getByRole('button', { name: 'Матч' });

  const closeActions: Array<() => Promise<void>> = [
    async () => {
      await page.getByRole('button', { name: 'Отмена' }).click();
    },
    async () => {
      await page.getByRole('button', { name: 'Закрыть' }).click();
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
    const dialog = page.getByRole('dialog', { name: 'Настройка матча' });
    await expect(dialog).toBeVisible();
    await expect(page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' })).toBeVisible();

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
  await expect(page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' })).toBeVisible();
  await page.getByRole('button', { name: 'Отмена' }).click();

  await openMatchSetup(page);
  await expect(page.getByTestId('home-picker').getByRole('button', { name: 'Arsenal' })).toBeVisible();

  const listTeamsCalls = await page.evaluate(
    () => (window as unknown as { __listTeamsCalls: number }).__listTeamsCalls,
  );
  expect(listTeamsCalls).toBe(2);
});
