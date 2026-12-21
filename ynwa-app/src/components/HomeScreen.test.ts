import { render, screen, fireEvent } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import HomeScreen from './HomeScreen.svelte';

describe('HomeScreen', () => {
  it('renders the Football::Code header', () => {
    render(HomeScreen);

    expect(
      screen.getByRole('heading', { name: 'Football::Code' }),
    ).toBeTruthy();
  });

  it('renders the pixel-art pitch illustration', () => {
    render(HomeScreen);

    expect(document.querySelector('svg.hero-pitch-svg')).toBeTruthy();
  });

  it('renders the three menu buttons', () => {
    render(HomeScreen);

    expect(screen.getByRole('button', { name: 'Мои команды' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Матч' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Как играть' })).toBeTruthy();
  });

  it('keeps "Мои команды" and "Матч" clicks as no-ops', async () => {
    render(HomeScreen);

    await fireEvent.click(screen.getByRole('button', { name: 'Мои команды' }));
    await fireEvent.click(screen.getByRole('button', { name: 'Матч' }));

    expect(
      screen.getByRole('heading', { name: 'Football::Code' }),
    ).toBeTruthy();
    expect(screen.queryByRole('dialog')).toBeNull();
  });
});
