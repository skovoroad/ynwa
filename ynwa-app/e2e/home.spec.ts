import { expect, test } from '@playwright/test';

test('renders the Home screen', async ({ page }) => {
  await page.goto('/');

  await expect(
    page.getByRole('heading', { name: 'Football::Code' }),
  ).toBeVisible();
  await expect(page.getByRole('button', { name: 'Мои команды' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Матч' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Как играть' })).toBeVisible();
  await expect(page.locator('svg.hero-pitch-svg')).toBeVisible();
});

test('keeps "Мои команды" and "Матч" clicks as no-ops', async ({ page }) => {
  await page.goto('/');

  await page.getByRole('button', { name: 'Мои команды' }).click();
  await page.getByRole('button', { name: 'Матч' }).click();

  await expect(
    page.getByRole('heading', { name: 'Football::Code' }),
  ).toBeVisible();
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('opens and navigates the How-to-Play modal', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Как играть' }).click();

  const dialog = page.getByRole('dialog', { name: 'Как играть' });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByText('1 / 4')).toBeVisible();

  const prev = dialog.getByRole('button', { name: 'Предыдущий кадр' });
  const next = dialog.getByRole('button', { name: 'Следующий кадр' });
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

  await dialog.getByRole('button', { name: 'Кадр 1' }).click();
  await expect(dialog.getByText('1 / 4')).toBeVisible();
});

test('closes the How-to-Play modal via Escape and backdrop', async ({ page }) => {
  await page.goto('/');

  await page.getByRole('button', { name: 'Как играть' }).click();
  await expect(page.getByRole('dialog', { name: 'Как играть' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);

  await page.getByRole('button', { name: 'Как играть' }).click();
  const dialog = page.getByRole('dialog', { name: 'Как играть' });
  await expect(dialog).toBeVisible();
  await page
    .getByTestId('guide-backdrop')
    .click({ position: { x: 8, y: 8 } });
  await expect(page.getByRole('dialog')).toHaveCount(0);
});

test('resets the How-to-Play modal to slide 1 on reopen', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Как играть' }).click();

  const dialog = page.getByRole('dialog', { name: 'Как играть' });
  await dialog.getByRole('button', { name: 'Следующий кадр' }).click();
  await expect(dialog.getByText('2 / 4')).toBeVisible();

  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Как играть' }).click();

  const reopened = page.getByRole('dialog', { name: 'Как играть' });
  await expect(reopened.getByText('1 / 4')).toBeVisible();
});
