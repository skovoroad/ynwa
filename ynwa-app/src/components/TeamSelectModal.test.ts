import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import TeamSelectModal from './TeamSelectModal.svelte';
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

function confirmButton(): HTMLButtonElement {
  return screen.getByTestId('team-select-confirm-btn') as HTMLButtonElement;
}

function searchInput(): HTMLInputElement {
  return screen.getByTestId('team-select-search') as HTMLInputElement;
}

function selectedNames() {
  return within(screen.getByTestId('team-select-picker'))
    .getAllByRole('button')
    .filter((button) => button.classList.contains('selected'))
    .map((button) => button.textContent?.trim());
}

async function renderLoaded(initialTeams: TeamSummary[] = teams) {
  listTeamsMock.mockResolvedValue(initialTeams);
  const result = render(TeamSelectModal, { open: true });
  await waitFor(() => {
    expect(listTeamsMock).toHaveBeenCalledTimes(1);
  });
  if (initialTeams.length > 0) {
    await waitFor(() => {
      expect(
        within(screen.getByTestId('team-select-list')).getAllByRole('button'),
      ).toHaveLength(initialTeams.length);
    });
  } else {
    await waitFor(() => {
      expect(screen.getByTestId('team-select-list').textContent?.trim()).toBe(
        messages.teamSelect.noTeams,
      );
    });
  }
  return result;
}

describe('TeamSelectModal', () => {
  beforeEach(() => {
    listTeamsMock.mockReset();
  });

  it('shows logical loading state with empty list and disabled confirm', async () => {
    const pending = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValue(pending.promise);

    render(TeamSelectModal, { open: true });

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });

    expect(confirmButton().disabled).toBe(true);
    expect(screen.getByTestId('team-select-list').children.length).toBe(0);
    expect(screen.getByTestId('team-select-list').textContent?.trim()).toBe('');
    expect(screen.queryByRole('progressbar')).toBeNull();
    expect(screen.queryByText(messages.teamSelect.noTeams)).toBeNull();

    pending.resolve(teams);

    await waitFor(() => {
      expect(
        within(screen.getByTestId('team-select-list')).getByText('Arsenal'),
      ).toBeTruthy();
    });
    expect(selectedNames()).toEqual(['Arsenal']);
    expect(confirmButton().disabled).toBe(false);
  });

  it('discards stale responses after closing and reopening', async () => {
    const flush = () => new Promise((resolve) => setTimeout(resolve, 0));
    const first = deferred<TeamSummary[]>();
    const second = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValueOnce(first.promise);
    listTeamsMock.mockReturnValueOnce(second.promise);

    const { rerender } = render(TeamSelectModal, { open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });

    await rerender({ open: false });
    await rerender({ open: true });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });

    second.resolve([{ team_id: 'fresh', display_name: 'Fresh FC' }]);
    await waitFor(() => {
      expect(screen.getByText('Fresh FC')).toBeTruthy();
    });

    first.resolve([{ team_id: 'stale', display_name: 'Stale FC' }]);
    await flush();
    expect(screen.getByText('Fresh FC')).toBeTruthy();
    expect(screen.queryByText('Stale FC')).toBeNull();
  });

  it('renders IDE-themed single-column layout with display-name-only rows', async () => {
    await renderLoaded();

    const dialog = screen.getByTestId('team-select-dialog');
    expect(dialog.classList.contains('modal-ide')).toBe(true);
    expect(dialog.classList.contains('modal-ucl')).toBe(false);
    expect(within(dialog).queryAllByRole('heading')).toHaveLength(0);
    expect(dialog.querySelector('header, .modal-top')).toBeNull();
    expect(screen.getByTestId('team-select-close-btn')).toBeTruthy();
    expect(screen.queryByTestId('team-select-label')).toBeNull();

    const pickers = dialog.querySelectorAll('[data-testid$="-picker"]');
    expect(pickers).toHaveLength(1);
    expect(dialog.querySelectorAll('input[type="text"]')).toHaveLength(1);

    const buttons = within(screen.getByTestId('team-select-list')).getAllByRole(
      'button',
    );
    expect(buttons).toHaveLength(teams.length);
    buttons.forEach((button, index) => {
      expect(button.textContent?.trim()).toBe(teams[index].display_name);
      expect(button.children).toHaveLength(1);
    });

    const confirm = confirmButton();
    const cancel = screen.getByTestId('team-select-cancel-btn');
    expect(
      confirm.compareDocumentPosition(cancel) &
        Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
  });

  it('filters teams and switches selection to the first visible match', async () => {
    await renderLoaded();

    expect(selectedNames()).toEqual(['Arsenal']);

    await fireEvent.input(searchInput(), { target: { value: 'Chel' } });

    expect(screen.queryByText('Arsenal')).toBeNull();
    expect(screen.getByText('Chelsea')).toBeTruthy();
    expect(selectedNames()).toEqual(['Chelsea']);
    expect(confirmButton().disabled).toBe(false);

    await fireEvent.input(searchInput(), { target: { value: 'No such team' } });

    expect(screen.getByText(messages.teamSelect.noSearchResults)).toBeTruthy();
    expect(confirmButton().disabled).toBe(true);

    await fireEvent.input(searchInput(), { target: { value: '' } });

    expect(
      within(screen.getByTestId('team-select-list')).getAllByRole('button'),
    ).toHaveLength(teams.length);
    expect(confirmButton().disabled).toBe(false);
  });

  it('resets search and refetches teams on reopen while keeping valid selection', async () => {
    listTeamsMock.mockResolvedValue(teams);
    const { rerender } = render(TeamSelectModal, { open: true });
    await waitFor(() => {
      expect(screen.getByText('Arsenal')).toBeTruthy();
    });

    await fireEvent.click(screen.getByRole('button', { name: 'Liverpool' }));
    await fireEvent.input(searchInput(), { target: { value: 'Liv' } });
    expect(searchInput().value).toBe('Liv');

    await rerender({ open: false });
    await rerender({ open: true });

    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(2);
    });
    await waitFor(() => {
      expect(searchInput().value).toBe('');
    });
    await waitFor(() => {
      expect(screen.getByText('Arsenal')).toBeTruthy();
    });
    expect(selectedNames()).toEqual(['Liverpool']);
  });

  it('shows empty state and disables confirm when no teams are returned', async () => {
    await renderLoaded([]);

    expect(screen.getByTestId('team-select-list').textContent?.trim()).toBe(
      messages.teamSelect.noTeams,
    );
    expect(confirmButton().disabled).toBe(true);
  });

  it('shows localized messages for all known API error codes and disables confirm', async () => {
    const cases: Array<[ApiErrorCode, string]> = [
      ['STORAGE_ERROR', messages.teamSelect.errors.STORAGE_ERROR],
      ['SIMULATION_ERROR', messages.teamSelect.errors.SIMULATION_ERROR],
      ['NOT_IMPLEMENTED', messages.teamSelect.errors.NOT_IMPLEMENTED],
    ];

    for (const [code, expectedMessage] of cases) {
      listTeamsMock.mockReset();
      listTeamsMock.mockRejectedValue({ code, message: 'backend detail' });

      const { unmount } = render(TeamSelectModal, { open: true });

      await waitFor(() => {
        expect(screen.getByTestId('team-select-error').textContent?.trim()).toBe(
          expectedMessage,
        );
      });
      expect(confirmButton().disabled).toBe(true);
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

      const { unmount } = render(TeamSelectModal, { open: true });

      await waitFor(() => {
        expect(screen.getByTestId('team-select-error').textContent?.trim()).toBe(
          messages.teamSelect.errors.unknown,
        );
      });
      expect(confirmButton().disabled).toBe(true);
      unmount();
    }
  });

  it('triggers onselect from confirm button, row double-click, and Enter', async () => {
    const onselect = vi.fn();
    const onclose = vi.fn();
    listTeamsMock.mockResolvedValue(teams);
    render(TeamSelectModal, { open: true, onselect, onclose });
    await waitFor(() => {
      expect(screen.getByText('Arsenal')).toBeTruthy();
    });

    await fireEvent.click(confirmButton());
    expect(onselect).toHaveBeenLastCalledWith(teams[0]);

    await fireEvent.dblClick(
      within(screen.getByTestId('team-select-list')).getByRole('button', {
        name: 'Liverpool',
      }),
    );
    expect(onselect).toHaveBeenLastCalledWith(teams[2]);

    await fireEvent.click(
      within(screen.getByTestId('team-select-list')).getByRole('button', {
        name: 'Chelsea',
      }),
    );
    await fireEvent.keyDown(searchInput(), { key: 'Enter' });
    expect(onselect).toHaveBeenLastCalledWith(teams[1]);
    expect(onclose).not.toHaveBeenCalled();
  });

  it('keeps confirmation as a no-op when onselect is omitted', async () => {
    const onclose = vi.fn();
    listTeamsMock.mockResolvedValue(teams);
    render(TeamSelectModal, { open: true, onclose });
    await waitFor(() => {
      expect(screen.getByText('Arsenal')).toBeTruthy();
    });

    await fireEvent.click(confirmButton());
    await fireEvent.dblClick(
      within(screen.getByTestId('team-select-list')).getByRole('button', {
        name: 'Chelsea',
      }),
    );
    await fireEvent.keyDown(searchInput(), { key: 'Enter' });

    expect(screen.getByTestId('team-select-dialog')).toBeTruthy();
    expect(onclose).not.toHaveBeenCalled();
  });

  it('ignores Enter while loading or when no team matches the filter', async () => {
    const pending = deferred<TeamSummary[]>();
    listTeamsMock.mockReturnValue(pending.promise);
    const onselect = vi.fn();
    render(TeamSelectModal, { open: true, onselect });
    await waitFor(() => {
      expect(listTeamsMock).toHaveBeenCalledTimes(1);
    });

    await fireEvent.keyDown(searchInput(), { key: 'Enter' });
    expect(onselect).not.toHaveBeenCalled();

    pending.resolve(teams);
    await waitFor(() => {
      expect(screen.getByText('Arsenal')).toBeTruthy();
    });

    await fireEvent.input(searchInput(), { target: { value: 'No such team' } });
    await fireEvent.keyDown(searchInput(), { key: 'Enter' });
    expect(onselect).not.toHaveBeenCalled();
  });

  it('closes via cancel, close button, Escape, and backdrop click', async () => {
    const closeActions: Array<() => Promise<unknown>> = [
      () => fireEvent.click(screen.getByTestId('team-select-cancel-btn')),
      () => fireEvent.click(screen.getByTestId('team-select-close-btn')),
      () => fireEvent.keyDown(window, { key: 'Escape' }),
      () => fireEvent.click(screen.getByTestId('team-select-backdrop')),
    ];

    for (const close of closeActions) {
      listTeamsMock.mockResolvedValue(teams);
      const onclose = vi.fn();
      const { unmount } = render(TeamSelectModal, { open: true, onclose });
      await waitFor(() => {
        expect(screen.getByTestId('team-select-dialog')).toBeTruthy();
      });

      await close();
      expect(onclose).toHaveBeenCalledTimes(1);
      unmount();
    }
  });
});
