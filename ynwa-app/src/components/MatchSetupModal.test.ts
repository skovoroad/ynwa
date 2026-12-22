import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import MatchSetupModal from './MatchSetupModal.svelte';
import { listTeams } from '../api/teams';
import type { ApiErrorCode, TeamSummary } from '../api/types';
import { messages } from '../i18n';

vi.mock('../api/teams', () => ({
  listTeams: vi.fn(),
}));

const listTeamsMock = vi.mocked(listTeams);

const teams: TeamSummary[] = [
  { team_id: 'arsenal', display_name: 'Arsenal' },
  { team_id: 'chelsea', display_name: 'Chelsea' },
  { team_id: 'liverpool', display_name: 'Liverpool' },
];

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function homePicker() {
  return within(screen.getByTestId('home-picker'));
}

function awayPicker() {
  return within(screen.getByTestId('away-picker'));
}

function startButton(): HTMLButtonElement {
  return screen.getByTestId('match-setup-start-btn') as HTMLButtonElement;
}

function selectedNames(container: ReturnType<typeof homePicker>) {
  return container
    .getAllByRole('button')
    .filter((button) => button.classList.contains('selected'))
    .map((button) => button.textContent?.trim());
}

async function renderLoaded(initialTeams: TeamSummary[] = teams) {
  listTeamsMock.mockResolvedValue(initialTeams);
  const result = render(MatchSetupModal, { open: true });
  await waitFor(() => {
    expect(listTeamsMock).toHaveBeenCalled();
  });
  if (initialTeams.length > 0) {
    await waitFor(() => {
      expect(
        screen.getAllByText(initialTeams[0].display_name).length,
      ).toBeGreaterThan(0);
    });
  } else {
    await waitFor(() => {
      expect(screen.getByTestId('home-list').textContent?.trim()).toBe(
        messages.matchSetup.noTeams,
      );
    });
  }
  return result;
}

describe('MatchSetupModal', () => {
  beforeEach(() => {
    listTeamsMock.mockReset();
  });

  it('shows logical loading state with empty lists and disabled start', async () => {
    const pending = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValue(pending.promise);

    render(MatchSetupModal, { open: true });

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });

    expect(startButton().disabled).toBe(true);
    expect(screen.getByTestId('home-list').children.length).toBe(0);
    expect(screen.getByTestId('home-list').textContent?.trim()).toBe('');
    expect(screen.getByTestId('away-list').children.length).toBe(0);
    expect(screen.getByTestId('away-list').textContent?.trim()).toBe('');
    expect(screen.queryByRole('progressbar')).toBeNull();
  });

  it('renders side labels, no heading, display-name-only rows, and auto-selects first two teams', async () => {
    await renderLoaded();

    const dialog = screen.getByTestId('match-setup-dialog');
    expect(within(dialog).queryAllByRole('heading')).toHaveLength(0);
    expect(screen.getByTestId('home-label').textContent?.trim()).toBe(
      messages.matchSetup.homeLabel,
    );
    expect(screen.getByTestId('away-label').textContent?.trim()).toBe(
      messages.matchSetup.awayLabel,
    );

    for (const listTestId of ['home-list', 'away-list']) {
      const buttons = within(screen.getByTestId(listTestId)).getAllByRole(
        'button',
      );
      expect(buttons).toHaveLength(teams.length);
      buttons.forEach((button, index) => {
        expect(button.textContent?.trim()).toBe(teams[index].display_name);
        expect(button.children).toHaveLength(1);
      });
    }

    expect(selectedNames(homePicker())).toEqual(['Arsenal']);
    expect(selectedNames(awayPicker())).toEqual(['Chelsea']);
    expect(startButton().disabled).toBe(false);
  });

  it('auto-selects the same team on both sides for a single team', async () => {
    await renderLoaded([teams[0]]);

    expect(selectedNames(homePicker())).toEqual(['Arsenal']);
    expect(selectedNames(awayPicker())).toEqual(['Arsenal']);
    expect(startButton().disabled).toBe(false);
  });

  it('filters each side independently without clearing the selection', async () => {
    await renderLoaded();

    await fireEvent.input(screen.getByTestId('home-search'), {
      target: { value: 'Chel' },
    });

    expect(homePicker().queryByText('Arsenal')).toBeNull();
    expect(homePicker().getByText('Chelsea')).toBeTruthy();
    expect(awayPicker().getByText('Arsenal')).toBeTruthy();
    expect(awayPicker().getByText('Chelsea')).toBeTruthy();
    expect(awayPicker().getByText('Liverpool')).toBeTruthy();
    expect(startButton().disabled).toBe(false);

    await fireEvent.input(screen.getByTestId('home-search'), {
      target: { value: '' },
    });
    expect(selectedNames(homePicker())).toEqual(['Arsenal']);

    await fireEvent.input(screen.getByTestId('home-search'), {
      target: { value: 'No such team' },
    });
    expect(homePicker().getByText(messages.matchSetup.noSearchResults)).toBeTruthy();
    expect(awayPicker().getByText('Arsenal')).toBeTruthy();
  });

  it('allows manual selection including mirror matches and swaps sides', async () => {
    await renderLoaded();

    await fireEvent.click(
      homePicker().getByRole('button', { name: 'Liverpool' }),
    );
    await fireEvent.click(
      awayPicker().getByRole('button', { name: 'Liverpool' }),
    );

    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Liverpool']);
    expect(startButton().disabled).toBe(false);

    await fireEvent.click(screen.getByTestId('match-setup-swap-btn'));
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Liverpool']);

    await fireEvent.click(
      homePicker().getByRole('button', { name: 'Arsenal' }),
    );
    await fireEvent.click(screen.getByTestId('match-setup-swap-btn'));
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Arsenal']);
  });

  it('shows empty state and disables start when no teams are returned', async () => {
    await renderLoaded([]);

    expect(screen.getByTestId('home-list').textContent?.trim()).toBe(
      messages.matchSetup.noTeams,
    );
    expect(screen.getByTestId('away-list').textContent?.trim()).toBe(
      messages.matchSetup.noTeams,
    );
    expect(startButton().disabled).toBe(true);
  });

  it('shows localized messages for all known API error codes and disables start', async () => {
    const cases: Array<[ApiErrorCode, string]> = [
      ['STORAGE_ERROR', messages.matchSetup.errors.STORAGE_ERROR],
      ['NOT_IMPLEMENTED', messages.matchSetup.errors.NOT_IMPLEMENTED],
    ];

    for (const [code, expectedMessage] of cases) {
      listTeamsMock.mockReset();
      listTeamsMock.mockRejectedValue({ code, message: 'backend detail' });

      const { unmount } = render(MatchSetupModal, { open: true });

      await waitFor(() => {
        expect(screen.getByTestId('match-setup-error').textContent?.trim()).toBe(
          expectedMessage,
        );
      });
      expect(startButton().disabled).toBe(true);
      unmount();
    }
  });

  it('falls back safely for unknown and unstructured errors', async () => {
    const failures: unknown[] = [
      { code: 'SOMETHING_NEW', message: 'unexpected' },
      new Error('transport crashed'),
    ];

    for (const failure of failures) {
      listTeamsMock.mockReset();
      listTeamsMock.mockRejectedValue(failure);

      const { unmount } = render(MatchSetupModal, { open: true });

      await waitFor(() => {
        expect(screen.getByTestId('match-setup-error').textContent?.trim()).toBe(
          messages.matchSetup.errors.unknown,
        );
      });
      expect(startButton().disabled).toBe(true);
      unmount();
    }
  });

  it('places start left of cancel and emits selected teams on start', async () => {
    const onstart = vi.fn();
    const onclose = vi.fn();
    listTeamsMock.mockResolvedValue(teams);
    render(MatchSetupModal, { open: true, onstart, onclose });
    await waitFor(() => {
      expect(homePicker().getByText('Arsenal')).toBeTruthy();
    });

    const start = startButton();
    const cancel = screen.getByTestId('match-setup-cancel-btn');
    expect(
      start.compareDocumentPosition(cancel) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();

    await fireEvent.click(
      homePicker().getByRole('button', { name: 'Liverpool' }),
    );
    await fireEvent.click(
      awayPicker().getByRole('button', { name: 'Arsenal' }),
    );
    await fireEvent.click(start);

    expect(onstart).toHaveBeenCalledTimes(1);
    expect(onstart).toHaveBeenCalledWith({
      homeTeam: teams[2],
      awayTeam: teams[0],
    });
    expect(onclose).toHaveBeenCalledTimes(1);
    expect(listTeamsMock).toHaveBeenCalledTimes(1);
  });

  it('closes via cancel, close button, Escape, and backdrop click', async () => {
    const closeActions: Array<() => Promise<unknown>> = [
      () => fireEvent.click(screen.getByTestId('match-setup-cancel-btn')),
      () => fireEvent.click(screen.getByTestId('match-setup-close-btn')),
      () => fireEvent.keyDown(window, { key: 'Escape' }),
      () => fireEvent.click(screen.getByTestId('match-setup-backdrop')),
    ];

    for (const close of closeActions) {
      listTeamsMock.mockResolvedValue(teams);
      const onclose = vi.fn();
      const { unmount } = render(MatchSetupModal, { open: true, onclose });
      await waitFor(() => {
        expect(screen.getByTestId('match-setup-dialog')).toBeTruthy();
      });

      await close();
      expect(onclose).toHaveBeenCalledTimes(1);
      unmount();
    }
  });

  it('refetches on reopen, preserves valid selections, and resets removed ones', async () => {
    listTeamsMock.mockResolvedValueOnce(teams);
    listTeamsMock.mockResolvedValueOnce([teams[2], teams[0]]);
    const { rerender } = render(MatchSetupModal, { open: true });
    await waitFor(() => {
      expect(homePicker().getByText('Arsenal')).toBeTruthy();
    });

    await fireEvent.click(
      homePicker().getByRole('button', { name: 'Liverpool' }),
    );
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Chelsea']);

    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });
    await waitFor(() => {
      expect(awayPicker().queryByText('Chelsea')).toBeNull();
    });

    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Arsenal']);
  });

  it('discards stale resolutions and rejections regardless of arrival order', async () => {
    const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

    // Case 1: stale response #1 arrives AFTER fresh response #2 (out-of-order).
    const firstOutOfOrder = deferred<TeamSummary[]>();
    const secondOutOfOrder = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValueOnce(firstOutOfOrder.promise);
    listTeamsMock.mockReturnValueOnce(secondOutOfOrder.promise);
    const { rerender } = render(MatchSetupModal, { open: true });

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });
    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });

    secondOutOfOrder.resolve([{ team_id: 'fresh', display_name: 'Fresh FC' }]);
    await waitFor(() => {
      expect(homePicker().getByText('Fresh FC')).toBeTruthy();
    });

    firstOutOfOrder.resolve([{ team_id: 'stale', display_name: 'Stale FC' }]);
    await flush();
    expect(homePicker().getByText('Fresh FC')).toBeTruthy();
    expect(screen.queryByText('Stale FC')).toBeNull();

    // Case 2: stale response #1 arrives BEFORE fresh response #2 while #2 is still loading.
    const firstEarly = deferred<TeamSummary[]>();
    const secondLate = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValueOnce(firstEarly.promise);
    listTeamsMock.mockReturnValueOnce(secondLate.promise);

    await rerender({ open: false });
    await rerender({ open: true });
    await rerender({ open: false });
    await rerender({ open: true });

    firstEarly.resolve([{ team_id: 'stale-early', display_name: 'Early Stale FC' }]);
    await flush();
    expect(screen.queryByText('Early Stale FC')).toBeNull();
    expect(startButton().disabled).toBe(true);

    secondLate.resolve([{ team_id: 'late-fresh', display_name: 'Late Fresh FC' }]);
    await waitFor(() => {
      expect(homePicker().getByText('Late Fresh FC')).toBeTruthy();
    });

    // Case 3: stale rejection #1 arrives AFTER fresh response #2.
    const staleReject = deferred<TeamSummary[]>();
    const freshAfterReject = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValueOnce(staleReject.promise);
    listTeamsMock.mockReturnValueOnce(freshAfterReject.promise);

    await rerender({ open: false });
    await rerender({ open: true });
    await rerender({ open: false });
    await rerender({ open: true });

    freshAfterReject.resolve([{ team_id: 'latest', display_name: 'Latest FC' }]);
    await waitFor(() => {
      expect(homePicker().getByText('Latest FC')).toBeTruthy();
    });

    staleReject.reject({ code: 'STORAGE_ERROR', message: 'stale failure' });
    await flush();
    expect(homePicker().getByText('Latest FC')).toBeTruthy();
    expect(screen.queryByTestId('match-setup-error')).toBeNull();
  });
});
