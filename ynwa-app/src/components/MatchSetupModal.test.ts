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
import type { TeamSummary } from '../api/types';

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
      expect(screen.getAllByText(initialTeams[0].display_name).length).toBeGreaterThan(0);
    });
  } else {
    await waitFor(() => {
      expect(screen.getAllByText('Нет доступных команд').length).toBeGreaterThan(0);
    });
  }
  return result;
}

describe('MatchSetupModal', () => {
  beforeEach(() => {
    listTeamsMock.mockReset();
  });

  it('shows logical loading state without spinner or empty-state message', async () => {
    const pending = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValue(pending.promise);

    render(MatchSetupModal, { open: true });

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });

    const start = screen.getByRole('button', { name: 'Начать матч' });
    expect((start as HTMLButtonElement).disabled).toBe(true);
    expect(screen.queryByText('Нет доступных команд')).toBeNull();
    expect(
      document.querySelector('.spinner, [role="progressbar"], [aria-busy="true"]'),
    ).toBeNull();
  });

  it('renders side labels and display-name-only rows, auto-selects first two teams', async () => {
    await renderLoaded();

    expect(screen.getByText('Хозяева')).toBeTruthy();
    expect(screen.getByText('Гости')).toBeTruthy();

    const dialog = screen.getByRole('dialog', { name: 'Настройка матча' });
    expect(dialog.querySelector('.opponent-swatch, .team-swatch-dot')).toBeNull();
    expect(dialog.querySelector('.status-badge, .invalid')).toBeNull();

    expect(selectedNames(homePicker())).toEqual(['Arsenal']);
    expect(selectedNames(awayPicker())).toEqual(['Chelsea']);
    expect(
      (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
        .disabled,
    ).toBe(false);
  });

  it('auto-selects the same team on both sides for a single team', async () => {
    await renderLoaded([teams[0]]);

    expect(selectedNames(homePicker())).toEqual(['Arsenal']);
    expect(selectedNames(awayPicker())).toEqual(['Arsenal']);
    expect(
      (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
        .disabled,
    ).toBe(false);
  });

  it('filters each side independently without clearing the selection', async () => {
    await renderLoaded();

    await fireEvent.input(
      screen.getByLabelText('Поиск команды среди хозяев'),
      { target: { value: 'Chel' } },
    );

    expect(homePicker().queryByText('Arsenal')).toBeNull();
    expect(homePicker().getByText('Chelsea')).toBeTruthy();
    expect(awayPicker().getByText('Arsenal')).toBeTruthy();
    expect(awayPicker().getByText('Chelsea')).toBeTruthy();
    expect(awayPicker().getByText('Liverpool')).toBeTruthy();
    expect(
      (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
        .disabled,
    ).toBe(false);

    await fireEvent.input(
      screen.getByLabelText('Поиск команды среди хозяев'),
      { target: { value: '' } },
    );
    expect(selectedNames(homePicker())).toEqual(['Arsenal']);

    await fireEvent.input(
      screen.getByLabelText('Поиск команды среди хозяев'),
      { target: { value: 'No such team' } },
    );
    expect(homePicker().getByText('Команды не найдены')).toBeTruthy();
    expect(awayPicker().getByText('Arsenal')).toBeTruthy();
  });

  it('allows manual selection including mirror matches and swaps sides', async () => {
    await renderLoaded();

    await fireEvent.click(homePicker().getByRole('button', { name: 'Liverpool' }));
    await fireEvent.click(awayPicker().getByRole('button', { name: 'Liverpool' }));

    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Liverpool']);
    expect(
      (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
        .disabled,
    ).toBe(false);

    await fireEvent.click(
      screen.getByRole('button', { name: 'Поменять стороны' }),
    );
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Liverpool']);

    await fireEvent.click(homePicker().getByRole('button', { name: 'Arsenal' }));
    await fireEvent.click(
      screen.getByRole('button', { name: 'Поменять стороны' }),
    );
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Arsenal']);
  });

  it('shows empty state and disables start when no teams are returned', async () => {
    await renderLoaded([]);

    expect(screen.getAllByText('Нет доступных команд').length).toBeGreaterThan(0);
    expect(
      (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);
  });

  it('shows a localized message for known storage errors and disables start', async () => {
    listTeamsMock.mockRejectedValue({
      code: 'STORAGE_ERROR',
      message: 'disk full',
    });

    render(MatchSetupModal, { open: true });

    await waitFor(() => {
      expect(
        screen.getByText('Не удалось загрузить команды: ошибка хранилища.'),
      ).toBeTruthy();
    });
    expect(
      (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
        .disabled,
    ).toBe(true);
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
        expect(
          screen.getByText('Не удалось загрузить команды. Попробуйте снова.'),
        ).toBeTruthy();
      });
      expect(
        (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
          .disabled,
      ).toBe(true);
      unmount();
    }
  });

  it('places "Начать матч" left of "Отмена" and keeps start as a no-op', async () => {
    const onclose = vi.fn();
    listTeamsMock.mockResolvedValue(teams);
    render(MatchSetupModal, { open: true, onclose });
    await waitFor(() => {
      expect(homePicker().getByText('Arsenal')).toBeTruthy();
    });

    const start = screen.getByRole('button', { name: 'Начать матч' });
    const cancel = screen.getByRole('button', { name: 'Отмена' });
    expect(
      start.compareDocumentPosition(cancel) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();

    await fireEvent.click(start);
    expect(onclose).not.toHaveBeenCalled();
    expect(screen.getByRole('dialog')).toBeTruthy();
    expect(listTeamsMock).toHaveBeenCalledTimes(1);
  });

  it('closes via "Отмена", close button, Escape, and backdrop click', async () => {
    const closeActions: Array<() => Promise<unknown>> = [
      () => fireEvent.click(screen.getByRole('button', { name: 'Отмена' })),
      () => fireEvent.click(screen.getByRole('button', { name: 'Закрыть' })),
      () => fireEvent.keyDown(window, { key: 'Escape' }),
      () => fireEvent.click(screen.getByTestId('match-setup-backdrop')),
    ];

    for (const close of closeActions) {
      listTeamsMock.mockResolvedValue(teams);
      const onclose = vi.fn();
      const { unmount } = render(MatchSetupModal, { open: true, onclose });
      await waitFor(() => {
        expect(screen.getByRole('dialog')).toBeTruthy();
      });

      await close();
      expect(onclose).toHaveBeenCalledTimes(1);
      unmount();
    }
  });

  it('refetches teams on reopen and ignores stale responses', async () => {
    const onclose = vi.fn();
    listTeamsMock.mockResolvedValue(teams);
    const { rerender } = render(MatchSetupModal, { open: true, onclose });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });
    await waitFor(() => {
      expect(homePicker().getByText('Arsenal')).toBeTruthy();
    });

    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });
  });

  it('discards a stale response when modal closes and reopens', async () => {
    const first = deferred<TeamSummary[]>();
    const second = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValueOnce(first.promise);
    listTeamsMock.mockReturnValueOnce(second.promise);
    const { rerender } = render(MatchSetupModal, { open: true });

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });
    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });

    first.resolve([{ team_id: 'stale', display_name: 'Stale FC' }]);
    second.resolve([{ team_id: 'fresh', display_name: 'Fresh FC' }]);
    await waitFor(() => {
      expect(homePicker().getByText('Fresh FC')).toBeTruthy();
    });
    expect(screen.queryByText('Stale FC')).toBeNull();
  });

  it('discards a stale rejection when modal closes and reopens', async () => {
    const first = deferred<TeamSummary[]>();
    const second = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValueOnce(first.promise);
    listTeamsMock.mockReturnValueOnce(second.promise);
    const { rerender } = render(MatchSetupModal, { open: true });

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });
    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });

    first.reject({ code: 'STORAGE_ERROR', message: 'stale failure' });
    second.resolve([{ team_id: 'fresh', display_name: 'Fresh FC' }]);
    await waitFor(() => {
      expect(homePicker().getByText('Fresh FC')).toBeTruthy();
    });
    expect(
      screen.queryByText('Не удалось загрузить команды: ошибка хранилища.'),
    ).toBeNull();
    expect(
      (screen.getByRole('button', { name: 'Начать матч' }) as HTMLButtonElement)
        .disabled,
    ).toBe(false);
  });

  it('preserves existing selections when modal reopens', async () => {
    listTeamsMock.mockResolvedValueOnce(teams).mockResolvedValueOnce(teams);
    const { rerender } = render(MatchSetupModal, { open: true });
    await waitFor(() => {
      expect(homePicker().getByText('Arsenal')).toBeTruthy();
    });

    await fireEvent.click(homePicker().getByRole('button', { name: 'Liverpool' }));
    await fireEvent.click(awayPicker().getByRole('button', { name: 'Arsenal' }));
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Arsenal']);

    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });
    await waitFor(() => {
      expect(homePicker().getByText('Liverpool')).toBeTruthy();
    });
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Arsenal']);
  });

  it('resets selections that disappeared when modal reopens', async () => {
    const nextTeams: TeamSummary[] = [
      { team_id: 'arsenal', display_name: 'Arsenal' },
      { team_id: 'derby', display_name: 'Derby' },
    ];
    listTeamsMock.mockResolvedValueOnce(teams).mockResolvedValueOnce(nextTeams);
    const { rerender } = render(MatchSetupModal, { open: true });
    await waitFor(() => {
      expect(homePicker().getByText('Arsenal')).toBeTruthy();
    });

    await fireEvent.click(homePicker().getByRole('button', { name: 'Liverpool' }));
    await fireEvent.click(awayPicker().getByRole('button', { name: 'Chelsea' }));
    expect(selectedNames(homePicker())).toEqual(['Liverpool']);
    expect(selectedNames(awayPicker())).toEqual(['Chelsea']);

    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });
    await waitFor(() => {
      expect(homePicker().getByText('Derby')).toBeTruthy();
    });
    expect(selectedNames(homePicker())).toEqual(['Arsenal']);
    expect(selectedNames(awayPicker())).toEqual(['Derby']);
  });
});
