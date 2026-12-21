import { render, screen, fireEvent } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import HowToPlayModal from './HowToPlayModal.svelte';

function renderOpen(onclose: () => void = () => {}) {
  return render(HowToPlayModal, { open: true, onclose });
}

function prevButton(): HTMLButtonElement {
  return screen.getByRole('button', {
    name: 'Предыдущий кадр',
  }) as HTMLButtonElement;
}

function nextButton(): HTMLButtonElement {
  return screen.getByRole('button', {
    name: 'Следующий кадр',
  }) as HTMLButtonElement;
}

describe('HowToPlayModal', () => {
  it('opens on slide 1 with previous disabled', () => {
    renderOpen();

    expect(screen.getByText('1 / 4')).toBeTruthy();
    expect(prevButton().disabled).toBe(true);
    expect(nextButton().disabled).toBe(false);
  });

  it('navigates slides with buttons and clamps at the boundaries', async () => {
    renderOpen();

    await fireEvent.click(nextButton());
    expect(screen.getByText('2 / 4')).toBeTruthy();

    await fireEvent.click(prevButton());
    expect(screen.getByText('1 / 4')).toBeTruthy();
    expect(prevButton().disabled).toBe(true);

    await fireEvent.click(nextButton());
    await fireEvent.click(nextButton());
    await fireEvent.click(nextButton());
    expect(screen.getByText('4 / 4')).toBeTruthy();
    expect(nextButton().disabled).toBe(true);

    await fireEvent.click(prevButton());
    expect(screen.getByText('3 / 4')).toBeTruthy();
  });

  it('navigates via indicator dots', async () => {
    renderOpen();

    await fireEvent.click(screen.getByRole('button', { name: 'Кадр 3' }));
    expect(screen.getByText('3 / 4')).toBeTruthy();
  });

  it('navigates with ArrowRight and ArrowLeft keys', async () => {
    renderOpen();

    await fireEvent.keyDown(window, { key: 'ArrowRight' });
    expect(screen.getByText('2 / 4')).toBeTruthy();

    await fireEvent.keyDown(window, { key: 'ArrowLeft' });
    expect(screen.getByText('1 / 4')).toBeTruthy();
  });

  it('closes via the close button', async () => {
    let closed = false;
    renderOpen(() => (closed = true));

    await fireEvent.click(screen.getByRole('button', { name: 'Закрыть' }));
    expect(closed).toBe(true);
  });

  it('closes via the confirm button', async () => {
    let closed = false;
    renderOpen(() => (closed = true));

    await fireEvent.click(screen.getByRole('button', { name: 'Понятно' }));
    expect(closed).toBe(true);
  });

  it('closes via Escape', async () => {
    let closed = false;
    renderOpen(() => (closed = true));

    await fireEvent.keyDown(window, { key: 'Escape' });
    expect(closed).toBe(true);
  });

  it('closes via backdrop click', async () => {
    let closed = false;
    renderOpen(() => (closed = true));

    await fireEvent.click(screen.getByTestId('guide-backdrop'));
    expect(closed).toBe(true);
  });

  it('resets to slide 1 when reopened', async () => {
    const { rerender } = renderOpen();

    await fireEvent.click(nextButton());
    expect(screen.getByText('2 / 4')).toBeTruthy();

    await rerender({ open: false });
    await rerender({ open: true });
    expect(screen.getByText('1 / 4')).toBeTruthy();
  });
});
