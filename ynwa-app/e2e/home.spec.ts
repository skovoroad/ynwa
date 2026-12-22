import { expect, test } from '@playwright/test';
import { mockTauriTeams } from './tauri-mock';

test('renders the Home screen', async ({ page }) => {
  await page.goto('/');

  await expect(
    page.getByRole('heading', { name: 'Football::Code' }),
  ).toBeVisible();
  await expect(page.getByTestId('home-my-teams-btn')).toBeVisible();
  await expect(page.getByTestId('home-match-btn')).toBeVisible();
  await expect(page.getByTestId('home-how-to-play-btn')).toBeVisible();
  await expect(page.locator('svg.hero-pitch-svg')).toBeVisible();
});

test('opens Edit Team Selection from My Teams button and returns focus on close', async ({
  page,
}) => {
  await mockTauriTeams(page, {
    teams: [{ team_id: 'arsenal', display_name: 'Arsenal' }],
  });
  await page.goto('/');

  const myTeamsButton = page.getByTestId('home-my-teams-btn');
  await myTeamsButton.click();

  const dialog = page.getByTestId('team-select-dialog');
  await expect(dialog).toBeVisible();
  await expect(
    page.getByTestId('team-select-list').getByRole('button', { name: 'Arsenal' }),
  ).toBeVisible();

  await page.getByTestId('team-select-cancel-btn').click();
  await expect(dialog).toHaveCount(0);
  await expect(myTeamsButton).toBeFocused();
});

test('opens and navigates the How-to-Play modal', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('home-how-to-play-btn').click();

  const dialog = page.getByTestId('guide-dialog');
  await expect(dialog).toBeVisible();
  await expect(dialog.getByText('1 / 4')).toBeVisible();

  const prev = dialog.getByTestId('guide-prev-btn');
  const next = dialog.getByTestId('guide-next-btn');
  await expect(prev).toBeDisabled();

  await next.click();
  await expect(dialog.getByText('2 / 4')).toBeVisible();
  await prev.click();
  await expect(dialog.getByText('1 / 4')).toBeVisible();

  await page.keyboard.press('ArrowRight');
  await expect(dialog.getByText('2 / 4')).toBeVisible();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  await expect(dialog.getByText('4 / 4')).toBeVisible();
  await expect(next).toBeDisabled();

  await page.keyboard.press('ArrowLeft');
  await expect(dialog.getByText('3 / 4')).toBeVisible();

  await dialog.getByTestId('guide-dot-0').click();
  await expect(dialog.getByText('1 / 4')).toBeVisible();
});

test('closes the How-to-Play modal via Escape and backdrop', async ({ page }) => {
  await page.goto('/');

  await page.getByTestId('home-how-to-play-btn').click();
  await expect(page.getByTestId('guide-dialog')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);

  await page.getByTestId('home-how-to-play-btn').click();
  await expect(page.getByTestId('guide-dialog')).toBeVisible();
  await page
    .getByTestId('guide-backdrop')
    .click({ position: { x: 8, y: 8 } });
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('resets the How-to-Play modal to slide 1 on reopen', async ({ page }) => {
  await page.goto('/');
  await page.getByTestId('home-how-to-play-btn').click();

  const dialog = page.getByTestId('guide-dialog');
  await dialog.getByTestId('guide-next-btn').click();
  await expect(dialog.getByText('2 / 4')).toBeVisible();

  await page.keyboard.press('Escape');
  await page.getByTestId('home-how-to-play-btn').click();

  const reopened = page.getByTestId('guide-dialog');
  await expect(reopened.getByText('1 / 4')).toBeVisible();
});
