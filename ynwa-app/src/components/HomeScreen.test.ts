import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import HomeScreen from './HomeScreen.svelte';
import { listTeams } from '../api/teams';

vi.mock('../api/teams', () => ({
  listTeams: vi.fn(),
}));

const listTeamsMock = vi.mocked(listTeams);

describe('HomeScreen', () => {
  beforeEach(() => {
    listTeamsMock.mockReset();
    listTeamsMock.mockResolvedValue([]);
  });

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

  it('keeps "Мои команды" clicks as a no-op', async () => {
    render(HomeScreen);

    await fireEvent.click(screen.getByRole('button', { name: 'Мои команды' }));

    expect(
      screen.getByRole('heading', { name: 'Football::Code' }),
    ).toBeTruthy();
    expect(screen.queryByRole('dialog')).toBeNull();
  });

  it('opens Match Team Selection from "Матч" and loads teams', async () => {
    render(HomeScreen);

    await fireEvent.click(screen.getByRole('button', { name: 'Матч' }));

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });
    expect(screen.getByRole('dialog', { name: 'Настройка матча' })).toBeTruthy();
  });
});
