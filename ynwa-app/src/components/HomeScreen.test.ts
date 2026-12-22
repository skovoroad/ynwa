import { render, screen, fireEvent, waitFor } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import HomeScreen from './HomeScreen.svelte';
import { listTeams } from '../api/teams';
import { messages } from '../i18n';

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

    expect(screen.getByTestId('home-my-teams-btn').textContent?.trim()).toBe(
      messages.home.myTeams,
    );
    expect(screen.getByTestId('home-match-btn').textContent?.trim()).toBe(
      messages.home.match,
    );
    expect(screen.getByTestId('home-how-to-play-btn').textContent?.trim()).toBe(
      messages.home.howToPlay,
    );
  });

  it('opens Edit Team Selection from My Teams button and returns focus on close', async () => {
    render(HomeScreen);

    const myTeamsButton = screen.getByTestId('home-my-teams-btn');
    await fireEvent.click(myTeamsButton);

    expect(screen.getByTestId('team-select-dialog')).toBeTruthy();
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });

    await fireEvent.click(screen.getByTestId('team-select-cancel-btn'));

    expect(screen.queryByTestId('team-select-dialog')).toBeNull();
    await waitFor(() => {
      expect(document.activeElement).toBe(myTeamsButton);
    });
  });

  it('opens Match Team Selection from Match button and loads teams', async () => {
    render(HomeScreen);

    await fireEvent.click(screen.getByTestId('home-match-btn'));

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });
    expect(screen.getByTestId('match-setup-dialog')).toBeTruthy();
  });
});
