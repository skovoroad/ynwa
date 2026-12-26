import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import MatchScreen from './MatchScreen.svelte';
import { runMatch } from '../api/simulation';
import type { MatchReplay, ReplayStage, TeamSummary } from '../api/types';
import { messages } from '../i18n';
import { resetRendererCache } from '../match/renderer2d';
import {
  FULLTIME_REACTION_DURATION_MS,
  GOAL_REACTION_DURATION_MS,
  resolvePlayerReaction,
  type ReactionScene,
} from '../match/reactions';

vi.mock('../api/simulation', () => ({
  runMatch: vi.fn(),
}));

vi.mock('../match/renderer2d', async (importOriginal) => {
  const actual = await importOriginal<typeof import('../match/renderer2d')>();
  return { ...actual, renderMatch: vi.fn(actual.renderMatch) };
});

const runMatchMock = vi.mocked(runMatch);
const renderMatchMock = vi.mocked(
  (await import('../match/renderer2d')).renderMatch,
);

beforeEach(() => {
  resetRendererCache();
});

afterEach(() => {
  resetRendererCache();
});

const homeTeam: TeamSummary = { team_id: 'arsenal', display_name: 'Arsenal' };
const awayTeam: TeamSummary = { team_id: 'chelsea', display_name: 'Chelsea' };

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

function sampleReplay(durationMs = 2000): MatchReplay {
  const positions = [
    { x_cm: 3400, z_cm: 1000 },
    { x_cm: 3400, z_cm: 2000 },
  ];
  return {
    header: {
      width_cm: 6800,
      length_cm: 10500,
      sample_rate_hz: 20,
      duration_ms: durationMs,
      teams: [homeTeam, awayTeam],
      players: [
        { team_index: 0, number: 1, name: 'Home GK' },
        { team_index: 1, number: 9, name: 'Away 9' },
      ],
      zones: [],
    },
    frames: [
      {
        timestamp_ms: 0,
        players: positions,
        ball: { x_cm: 3400, y_cm: 0, z_cm: 1500 },
        ball_owner: null,
      },
      {
        timestamp_ms: durationMs,
        players: positions,
        ball: { x_cm: 3400, y_cm: 0, z_cm: 1500 },
        ball_owner: null,
      },
    ],
    events: [
      {
        kind: 'stats_snapshot',
        timestamp_ms: 0,
        team_stats: [{ score: 0 }, { score: 0 }],
      },
      {
        kind: 'stats_snapshot',
        timestamp_ms: 1000,
        team_stats: [{ score: 1 }, { score: 2 }],
      },
    ],
  };
}

function stagedReplay(
  durationMs: number,
  stageChanges: Array<[number, ReplayStage]>,
): MatchReplay {
  const replay = sampleReplay(durationMs);
  replay.events = [
    {
      kind: 'stats_snapshot',
      timestamp_ms: 0,
      team_stats: [{ score: 0 }, { score: 0 }],
    },
    ...stageChanges.map(([timestamp_ms, stage]) => ({
      kind: 'stage_change' as const,
      timestamp_ms,
      stage,
    })),
  ];
  return replay;
}

function goalReplay(durationMs = 2000, goalMs = 1000): MatchReplay {
  const replay = sampleReplay(durationMs);
  replay.events = [
    {
      kind: 'stats_snapshot',
      timestamp_ms: 0,
      team_stats: [{ score: 0 }, { score: 0 }],
    },
    {
      kind: 'stats_snapshot',
      timestamp_ms: goalMs,
      team_stats: [{ score: 1 }, { score: 0 }],
    },
  ];
  return replay;
}

function winnerReplay(
  durationMs = 500,
  homeScore = 1,
  awayScore = 0,
): MatchReplay {
  const replay = sampleReplay(durationMs);
  replay.events = [
    {
      kind: 'stats_snapshot',
      timestamp_ms: 0,
      team_stats: [{ score: 0 }, { score: 0 }],
    },
    {
      kind: 'stats_snapshot',
      timestamp_ms: durationMs,
      team_stats: [{ score: homeScore }, { score: awayScore }],
    },
  ];
  return replay;
}

function goalAndWinnerReplay(): MatchReplay {
  const replay = sampleReplay(1000);
  replay.events = [
    {
      kind: 'stats_snapshot',
      timestamp_ms: 0,
      team_stats: [{ score: 0 }, { score: 0 }],
    },
    {
      kind: 'stats_snapshot',
      timestamp_ms: 500,
      team_stats: [{ score: 1 }, { score: 0 }],
    },
  ];
  return replay;
}

function lastReaction(): ReactionScene | null | undefined {
  const calls = renderMatchMock.mock.calls;
  const options = calls[calls.length - 1]?.[1] as
    | { reaction?: ReactionScene | null }
    | undefined;
  return options?.reaction;
}

function createCanvasContext() {
  const ctx = {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 1,
    font: '',
    textAlign: '',
    textBaseline: '',
    fillRect: vi.fn(),
    strokeRect: vi.fn(),
    beginPath: vi.fn(),
    closePath: vi.fn(),
    setLineDash: vi.fn(),
    moveTo: vi.fn(),
    lineTo: vi.fn(),
    arc: vi.fn(),
    ellipse: vi.fn(),
    fill: vi.fn(),
    stroke: vi.fn(),
    fillText: vi.fn(),
    strokeText: vi.fn(),
    save: vi.fn(),
    restore: vi.fn(),
    setTransform: vi.fn(),
    drawImage: vi.fn(),
  };
  return ctx as unknown as CanvasRenderingContext2D & {
    fillText: ReturnType<typeof vi.fn>;
  };
}

function installRaf() {
  let nextId = 1;
  const callbacks = new Map<number, FrameRequestCallback>();
  const request = vi.fn((callback: FrameRequestCallback) => {
    const id = nextId;
    nextId += 1;
    callbacks.set(id, callback);
    return id;
  });
  const cancel = vi.fn((id: number) => {
    callbacks.delete(id);
  });
  vi.stubGlobal('requestAnimationFrame', request);
  vi.stubGlobal('cancelAnimationFrame', cancel);
  return {
    request,
    cancel,
    pending: () => callbacks.size,
    step(now: number) {
      const entries = [...callbacks.entries()];
      callbacks.clear();
      for (const [, callback] of entries) {
        callback(now);
      }
    },
  };
}

function renderScreen(onexit = vi.fn()) {
  const result = render(MatchScreen, { homeTeam, awayTeam, onexit });
  return { ...result, onexit };
}

function playButton(): HTMLButtonElement {
  return screen.getByTestId('match-play-btn') as HTMLButtonElement;
}

async function waitReady() {
  await waitFor(() => {
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);
    expect(playButton().disabled).toBe(false);
  });
}

describe('MatchScreen layout', () => {
  let ctx: ReturnType<typeof createCanvasContext>;

  beforeEach(() => {
    runMatchMock.mockReset();
    renderMatchMock.mockClear();
    ctx = createCanvasContext();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      ctx as unknown as CanvasRenderingContext2D,
    );
    vi.stubGlobal('ResizeObserver', undefined);
    vi.stubGlobal('requestAnimationFrame', vi.fn());
    vi.stubGlobal('cancelAnimationFrame', vi.fn());
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it('renders four layout zones with scoreboard/full-time slot left, Exit right, no camera/editor controls, empty sidebar, and non-interactive progress', async () => {
    runMatchMock.mockResolvedValue(sampleReplay());
    renderScreen();
    await waitReady();

    const toolbar = screen.getByTestId('match-toolbar');
    const left = within(toolbar).getByTestId('match-toolbar-left');
    const right = within(toolbar).getByTestId('match-toolbar-right');
    const scoreboard = within(left).getByTestId('match-scoreboard');
    expect(scoreboard.textContent).toContain(homeTeam.display_name);
    expect(scoreboard.textContent).toContain(awayTeam.display_name);
    expect(
      left.compareDocumentPosition(right) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();

    const toolbarButtons = within(toolbar).getAllByRole('button');
    expect(toolbarButtons).toHaveLength(1);
    expect(toolbarButtons[0]).toBe(screen.getByTestId('match-exit-btn'));
    expect(toolbarButtons[0].textContent?.trim()).toBe(messages.match.exit);
    expect(screen.queryByTestId('match-camera-toggle')).toBeNull();
    expect(screen.queryByTestId('match-editor-btn')).toBeNull();

    const sidebar = screen.getByTestId('match-sidebar');
    expect(sidebar.children).toHaveLength(0);
    expect(sidebar.textContent?.trim()).toBe('');

    const progress = screen.getByTestId('match-progress');
    expect(progress.tagName).not.toBe('INPUT');
    expect(screen.queryByRole('slider')).toBeNull();
    expect(screen.getByTestId('match-main').querySelector('canvas')).toBe(
      screen.getByTestId('match-pitch-canvas'),
    );

    const clockBefore = screen.getByTestId('match-clock').textContent;
    await fireEvent.click(progress, { clientX: 99 });
    await fireEvent.pointerDown(progress, { clientX: 99 });
    expect(screen.getByTestId('match-clock').textContent).toBe(clockBefore);
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);
  });

  it('starts playing automatically once ready and renders frame 0 immediately', async () => {
    const pending = deferred<MatchReplay>();
    runMatchMock.mockReturnValue(pending.promise);
    const raf = installRaf();
    renderScreen();

    expect(playButton().disabled).toBe(true);
    expect(playButton().textContent?.trim()).toBe(messages.match.preparing);
    expect(screen.getByTestId('match-pitch-canvas')).toBeTruthy();
    expect(raf.request).not.toHaveBeenCalled();

    pending.resolve(sampleReplay());
    await waitReady();

    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:00');
    expect(screen.getByTestId('match-score').textContent?.trim()).toBe('0 : 0');
    expect(raf.request).toHaveBeenCalledTimes(1);
    expect(raf.pending()).toBe(1);
    expect(ctx.fillText).toHaveBeenCalled();
  });

  it('plays at 1x updating clock, progress, live score, full-time badge beside scoreboard, and replay restart', async () => {
    const replay = sampleReplay(2000);
    runMatchMock.mockResolvedValue(replay);
    const raf = installRaf();
    renderScreen();
    await waitReady();

    expect(raf.request).toHaveBeenCalled();
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);

    raf.step(0);
    raf.step(1000);
    await tick();

    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:01');
    expect(screen.getByTestId('match-score').textContent?.trim()).toBe('1 : 2');
    const fill = screen.getByTestId('match-progress-fill');
    expect(fill.style.width).toBe('50%');
    expect(screen.queryByTestId('match-fulltime-badge')).toBeNull();

    raf.step(1000 + GOAL_REACTION_DURATION_MS);
    await tick();
    raf.step(2000 + GOAL_REACTION_DURATION_MS);
    await tick();
    raf.step(3000 + GOAL_REACTION_DURATION_MS);
    await tick();
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:02');
    expect(playButton().textContent?.trim()).toBe(messages.match.replay);
    const badge = screen.getByTestId('match-fulltime-badge');
    expect(badge.textContent?.trim()).toBe(messages.match.fullTime);
    const left = screen.getByTestId('match-toolbar-left');
    const scoreboard = within(left).getByTestId('match-scoreboard');
    expect(badge.parentElement).toBe(left);
    expect(
      scoreboard.compareDocumentPosition(badge) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();

    await fireEvent.click(playButton());
    await tick();
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:00');
    expect(screen.getByTestId('match-score').textContent?.trim()).toBe('0 : 0');
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);
    expect(screen.queryByTestId('match-fulltime-badge')).toBeNull();
  });

  it('toggles play, pause, resume, and replay with Space from auto-started playback and ignores it during loading and open modals', async () => {
    const pending = deferred<MatchReplay>();
    runMatchMock.mockReturnValueOnce(pending.promise);
    const raf = installRaf();
    renderScreen();

    await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    expect(raf.request).not.toHaveBeenCalled();
    expect(playButton().disabled).toBe(true);

    pending.resolve(sampleReplay(2000));
    await waitReady();
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);
    expect(raf.request).toHaveBeenCalledTimes(1);

    raf.step(0);
    raf.step(500);
    await tick();
    await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    expect(playButton().textContent?.trim()).toBe(messages.match.resume);
    expect(raf.pending()).toBe(0);

    await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);

    raf.step(500);
    raf.step(2000);
    await tick();
    expect(screen.getByTestId('match-score').textContent?.trim()).toBe('1 : 2');
    raf.step(2000 + GOAL_REACTION_DURATION_MS);
    await tick();
    raf.step(3000 + GOAL_REACTION_DURATION_MS);
    await tick();
    raf.step(4000 + GOAL_REACTION_DURATION_MS);
    await tick();
    expect(playButton().textContent?.trim()).toBe(messages.match.replay);

    await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    await tick();
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:00');

    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    expect(screen.getByTestId('match-exit-dialog')).toBeTruthy();
    const callsBefore = raf.request.mock.calls.length;
    await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    expect(raf.request.mock.calls.length).toBe(callsBefore);
    await fireEvent.click(screen.getByTestId('match-exit-cancel-btn'));
    expect(screen.queryByTestId('match-exit-dialog')).toBeNull();
  });

  it('ignores Space while the error modal is open', async () => {
    const pending = deferred<MatchReplay>();
    runMatchMock.mockRejectedValueOnce({
      code: 'SIMULATION_ERROR',
      message: 'failed',
    });
    runMatchMock.mockReturnValueOnce(pending.promise);
    const raf = installRaf();
    renderScreen();

    await waitFor(() => {
      expect(screen.getByTestId('match-error-dialog')).toBeTruthy();
    });
    const callsBefore = runMatchMock.mock.calls.length;

    await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
    await tick();

    expect(runMatchMock).toHaveBeenCalledTimes(callsBefore);
    expect(raf.request).not.toHaveBeenCalled();
    expect(screen.getByTestId('match-error-dialog')).toBeTruthy();
    expect(playButton().textContent?.trim()).toBe(messages.match.start);
    expect(playButton().disabled).toBe(false);
  });

  it('shows localized error modal for structured and unknown failures and retries via Start', async () => {
    const failures: Array<[unknown, string]> = [
      [
        { code: 'SIMULATION_ERROR', message: 'backend detail' },
        messages.match.errors.SIMULATION_ERROR,
      ],
      [
        { code: 'BRAND_NEW_CODE', message: 'unexpected' },
        messages.match.errors.unknown,
      ],
      [new Error('transport failed'), messages.match.errors.unknown],
    ];

    for (const [failure, expectedMessage] of failures) {
      runMatchMock.mockReset();
      const pending = deferred<MatchReplay>();
      runMatchMock.mockRejectedValueOnce(failure);
      runMatchMock.mockReturnValueOnce(pending.promise);
      const view = renderScreen();

      await waitFor(() => {
        expect(screen.getByTestId('match-error-dialog')).toBeTruthy();
      });
      expect(screen.getByTestId('match-error-message').textContent?.trim()).toBe(
        expectedMessage,
      );

      await fireEvent.click(screen.getByTestId('match-error-close-btn'));
      expect(screen.queryByTestId('match-error-dialog')).toBeNull();
      expect(playButton().disabled).toBe(false);
      expect(playButton().textContent?.trim()).toBe(messages.match.start);

      await fireEvent.click(playButton());
      expect(runMatchMock).toHaveBeenCalledTimes(2);
      expect(playButton().disabled).toBe(true);
      expect(playButton().textContent?.trim()).toBe(messages.match.preparing);

      pending.resolve(sampleReplay());
      await waitReady();
      expect(playButton().textContent?.trim()).toBe(messages.match.pause);
      view.unmount();
    }
  });

  it('dismisses the error modal via button, Escape, and backdrop', async () => {
    const dismissals: Array<() => Promise<unknown>> = [
      () => fireEvent.click(screen.getByTestId('match-error-close-btn')),
      () => fireEvent.keyDown(window, { key: 'Escape' }),
      () => fireEvent.click(screen.getByTestId('match-error-backdrop')),
    ];

    for (const dismiss of dismissals) {
      runMatchMock.mockReset();
      runMatchMock.mockRejectedValueOnce({
        code: 'SIMULATION_ERROR',
        message: 'failed',
      });
      const view = renderScreen();
      await waitFor(() => {
        expect(screen.getByTestId('match-error-dialog')).toBeTruthy();
      });

      await dismiss();
      expect(screen.queryByTestId('match-error-dialog')).toBeNull();
      expect(playButton().disabled).toBe(false);
      view.unmount();
    }
  });

  it('always opens exit confirmation in loading, paused, playing, finished, and error states, and preserves state on cancel', async () => {
    const states = ['loading', 'paused', 'playing', 'finished', 'error'] as const;

    for (const state of states) {
      runMatchMock.mockReset();
      const pending = deferred<MatchReplay>();
      if (state === 'loading') {
        runMatchMock.mockReturnValueOnce(pending.promise);
      } else if (state === 'error') {
        runMatchMock.mockRejectedValueOnce({
          code: 'SIMULATION_ERROR',
          message: 'failed',
        });
      } else {
        runMatchMock.mockResolvedValueOnce(
          sampleReplay(state === 'finished' ? 500 : 2000),
        );
      }
      const raf = installRaf();
      const view = renderScreen();

      if (state === 'loading') {
        await waitFor(() => {
          expect(playButton().textContent?.trim()).toBe(messages.match.preparing);
        });
      } else if (state === 'error') {
        await waitFor(() => {
          expect(screen.getByTestId('match-error-dialog')).toBeTruthy();
        });
        await fireEvent.click(screen.getByTestId('match-error-close-btn'));
      } else {
        await waitReady();
      }

      let labelBefore = playButton().textContent?.trim();
      if (state === 'paused') {
        raf.step(0);
        raf.step(500);
        await tick();
        await fireEvent.click(playButton());
        labelBefore = messages.match.resume;
      } else if (state === 'finished') {
        raf.step(0);
        raf.step(500);
        await tick();
        labelBefore = messages.match.replay;
      }
      const callsBefore = runMatchMock.mock.calls.length;
      const clockBefore = screen.getByTestId('match-clock').textContent;

      await fireEvent.click(screen.getByTestId('match-exit-btn'));
      expect(screen.getByTestId('match-exit-dialog')).toBeTruthy();
      await fireEvent.click(screen.getByTestId('match-exit-cancel-btn'));
      expect(screen.queryByTestId('match-exit-dialog')).toBeNull();
      expect(screen.getByTestId('match-screen')).toBeTruthy();
      expect(playButton().textContent?.trim()).toBe(labelBefore);
      expect(runMatchMock).toHaveBeenCalledTimes(callsBefore);
      if (state !== 'finished') {
        expect(screen.getByTestId('match-clock').textContent).toBe(clockBefore);
      }

      if (state === 'loading') {
        pending.resolve(sampleReplay());
        await waitReady();
      }
      view.unmount();
    }
  });

  it('keeps the in-flight request settling into an error after canceling exit during loading', async () => {
    const pending = deferred<MatchReplay>();
    runMatchMock.mockReturnValue(pending.promise);
    renderScreen();
    await waitFor(() => {
      expect(playButton().textContent?.trim()).toBe(messages.match.preparing);
    });

    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    expect(screen.getByTestId('match-exit-dialog')).toBeTruthy();
    await fireEvent.click(screen.getByTestId('match-exit-cancel-btn'));
    expect(screen.queryByTestId('match-exit-dialog')).toBeNull();
    expect(playButton().textContent?.trim()).toBe(messages.match.preparing);
    expect(runMatchMock).toHaveBeenCalledTimes(1);

    pending.reject({ code: 'SIMULATION_ERROR', message: 'failed after cancel' });

    await waitFor(() => {
      expect(screen.getByTestId('match-error-dialog')).toBeTruthy();
    });
    expect(screen.getByTestId('match-screen')).toBeTruthy();
    expect(screen.getByTestId('match-error-message').textContent?.trim()).toBe(
      messages.match.errors.SIMULATION_ERROR,
    );
    expect(runMatchMock).toHaveBeenCalledTimes(1);

    await fireEvent.click(screen.getByTestId('match-error-close-btn'));
    expect(screen.queryByTestId('match-error-dialog')).toBeNull();
    expect(playButton().disabled).toBe(false);
    expect(playButton().textContent?.trim()).toBe(messages.match.start);
  });

  it('shows the finished match message in exit confirmation after full time', async () => {
    runMatchMock.mockResolvedValue(sampleReplay(500));
    const raf = installRaf();
    renderScreen();
    await waitReady();

    raf.step(0);
    raf.step(500);
    await tick();
    expect(playButton().textContent?.trim()).toBe(messages.match.replay);

    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    const dialog = screen.getByTestId('match-exit-dialog');
    expect(dialog.textContent).toContain(messages.match.exitConfirmFinishedMessage);
    expect(dialog.textContent).not.toContain(messages.match.exitConfirmMessage);
    await fireEvent.click(screen.getByTestId('match-exit-cancel-btn'));

    // After replay starts, the match is active again and the warning returns.
    await fireEvent.click(playButton());
    await tick();
    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    expect(screen.getByTestId('match-exit-dialog').textContent).toContain(
      messages.match.exitConfirmMessage,
    );
  });

  it('cancels exit confirmation via Escape and backdrop', async () => {
    runMatchMock.mockResolvedValue(sampleReplay());
    renderScreen();
    await waitReady();

    for (const cancel of [
      () => fireEvent.keyDown(window, { key: 'Escape' }),
      () => fireEvent.click(screen.getByTestId('match-exit-backdrop')),
    ]) {
      await fireEvent.click(screen.getByTestId('match-exit-btn'));
      expect(screen.getByTestId('match-exit-dialog')).toBeTruthy();
      await cancel();
      expect(screen.queryByTestId('match-exit-dialog')).toBeNull();
      expect(screen.getByTestId('match-screen')).toBeTruthy();
    }
  });

  it('confirms exit, returns home, and discards late resolves and rejections of in-flight requests', async () => {
    const pending = deferred<MatchReplay>();
    runMatchMock.mockReturnValue(pending.promise);
    const first = renderScreen();

    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    await fireEvent.click(screen.getByTestId('match-exit-confirm-btn'));
    expect(first.onexit).toHaveBeenCalledTimes(1);
    expect(screen.queryByTestId('match-exit-dialog')).toBeNull();

    pending.resolve(sampleReplay());
    await tick();
    expect(playButton().textContent?.trim()).toBe(messages.match.preparing);
    expect(screen.queryByTestId('match-fulltime-badge')).toBeNull();
    first.unmount();

    // Stale rejection after confirm must not open an error modal.
    const pendingReject = deferred<MatchReplay>();
    runMatchMock.mockReset();
    runMatchMock.mockReturnValueOnce(pendingReject.promise);
    const second = renderScreen();
    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    await fireEvent.click(screen.getByTestId('match-exit-confirm-btn'));
    pendingReject.reject({ code: 'SIMULATION_ERROR', message: 'late' });
    await tick();
    expect(screen.queryByTestId('match-error-dialog')).toBeNull();
    expect(second.onexit).toHaveBeenCalledTimes(1);
  });

  it('discards stale in-flight responses after exit during a retry', async () => {
    runMatchMock.mockReset();
    const retryPending = deferred<MatchReplay>();
    runMatchMock.mockRejectedValueOnce({
      code: 'SIMULATION_ERROR',
      message: 'first failure',
    });
    runMatchMock.mockReturnValueOnce(retryPending.promise);
    const { onexit } = renderScreen();

    await waitFor(() => {
      expect(screen.getByTestId('match-error-dialog')).toBeTruthy();
    });
    await fireEvent.click(screen.getByTestId('match-error-close-btn'));
    await fireEvent.click(playButton());
    expect(playButton().textContent?.trim()).toBe(messages.match.preparing);

    await fireEvent.click(screen.getByTestId('match-exit-btn'));
    await fireEvent.click(screen.getByTestId('match-exit-confirm-btn'));
    expect(onexit).toHaveBeenCalledTimes(1);

    retryPending.resolve(sampleReplay());
    await tick();
    expect(screen.queryByTestId('match-error-dialog')).toBeNull();
    expect(playButton().textContent?.trim()).toBe(messages.match.preparing);
  });

  it('redraws the empty pitch on window resize during loading without errors', async () => {
    runMatchMock.mockReturnValue(deferred<MatchReplay>().promise);
    const widthSpy = vi
      .spyOn(HTMLElement.prototype, 'clientWidth', 'get')
      .mockReturnValue(800);
    const heightSpy = vi
      .spyOn(HTMLElement.prototype, 'clientHeight', 'get')
      .mockReturnValue(600);
    const rectSpy = vi
      .spyOn(HTMLElement.prototype, 'getBoundingClientRect')
      .mockReturnValue({
        x: 0,
        y: 0,
        width: 800,
        height: 600,
        top: 0,
        left: 0,
        right: 800,
        bottom: 600,
        toJSON: () => ({}),
      });

    renderScreen();
    const canvas = screen.getByTestId('match-pitch-canvas') as HTMLCanvasElement;
    await waitFor(() => {
      expect(canvas.width).toBeGreaterThan(0);
    });
    const initialWidth = canvas.width;

    widthSpy.mockReturnValue(1200);
    rectSpy.mockReturnValue({
      x: 0,
      y: 0,
      width: 1200,
      height: 600,
      top: 0,
      left: 0,
      right: 1200,
      bottom: 600,
      toJSON: () => ({}),
    });
    heightSpy.mockReturnValue(600);
    await fireEvent(window, new Event('resize'));
    await waitFor(() => {
      expect(canvas.width).toBeGreaterThan(initialWidth);
    });
    expect(screen.getByTestId('match-screen')).toBeTruthy();
  });

  it('advances setup stages at 2x and returns to 1x after crossing into play', async () => {
    const replay = stagedReplay(4000, [
      [0, 'setup'],
      [2000, 'play'],
    ]);
    runMatchMock.mockResolvedValue(replay);
    const raf = installRaf();
    renderScreen();
    await waitReady();

    raf.step(0);
    raf.step(600);
    await tick();
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '1200',
    );
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:01');

    raf.step(1100);
    await tick();
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '2100',
    );
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:02');

    raf.step(1200);
    await tick();
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '2200',
    );
  });

  it('transitions cleanly to finished for zero-duration replays', async () => {
    runMatchMock.mockResolvedValue(sampleReplay(0));
    const raf = installRaf();
    renderScreen();

    await waitFor(() => {
      expect(playButton().textContent?.trim()).toBe(messages.match.replay);
    });
    expect(playButton().disabled).toBe(false);
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:00');
    expect(screen.getByTestId('match-fulltime-badge').textContent?.trim()).toBe(
      messages.match.fullTime,
    );
    expect(raf.request).not.toHaveBeenCalled();
  });

  it('clamps playback to a goal timestamp, freezes time for the goal reaction, updates score without a goal badge, and resumes without re-triggering', async () => {
    runMatchMock.mockResolvedValue(goalReplay(2000, 1000));
    const raf = installRaf();
    renderScreen();
    await waitReady();

    raf.step(0);
    raf.step(1500);
    await tick();

    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:01');
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '1000',
    );
    expect(screen.getByTestId('match-score').textContent?.trim()).toBe('1 : 0');
    expect(screen.queryByTestId('match-goal-badge')).toBeNull();
    expect(screen.queryByTestId('match-fulltime-badge')).toBeNull();
    expect(within(screen.getByTestId('match-toolbar')).getAllByRole('button')).toHaveLength(1);
    expect(lastReaction()).toEqual({
      kind: 'goal',
      scoringTeam: 0,
      elapsedMs: 0,
      durationMs: GOAL_REACTION_DURATION_MS,
    });

    raf.step(1500 + GOAL_REACTION_DURATION_MS / 2);
    await tick();
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:01');
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '1000',
    );
    expect(lastReaction()).toMatchObject({
      kind: 'goal',
      elapsedMs: GOAL_REACTION_DURATION_MS / 2,
    });
    expect(raf.pending()).toBe(1);

    raf.step(1500 + GOAL_REACTION_DURATION_MS);
    await tick();
    expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:01');
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '1000',
    );
    expect(lastReaction()).toBeNull();
    expect(raf.pending()).toBe(1);

    raf.step(1600 + GOAL_REACTION_DURATION_MS);
    await tick();
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '1100',
    );
    expect(screen.getByTestId('match-score').textContent?.trim()).toBe('1 : 0');
    expect(lastReaction()).toBeNull();
    expect(raf.pending()).toBe(1);

    raf.step(3000);
    await tick();
    expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
      '1300',
    );
    expect(screen.getByTestId('match-score').textContent?.trim()).toBe('1 : 0');
    expect(lastReaction()).toBeNull();
    expect(playButton().textContent?.trim()).toBe(messages.match.pause);
    expect(raf.pending()).toBe(1);
  });

  it.each(['button', 'space'] as const)(
    'freezes and resumes a goal reaction cleanly via %s',
    async (control) => {
      runMatchMock.mockResolvedValue(goalReplay(2000, 1000));
      const raf = installRaf();
      renderScreen();
      await waitReady();

      raf.step(0);
      raf.step(1500);
      await tick();
      raf.step(1500 + GOAL_REACTION_DURATION_MS / 2);
      await tick();
      expect(lastReaction()).toMatchObject({
        kind: 'goal',
        elapsedMs: GOAL_REACTION_DURATION_MS / 2,
      });

      if (control === 'button') {
        await fireEvent.click(playButton());
      } else {
        await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
      }
      expect(playButton().textContent?.trim()).toBe(messages.match.resume);
      expect(raf.pending()).toBe(0);
      expect(lastReaction()).toMatchObject({
        kind: 'goal',
        elapsedMs: GOAL_REACTION_DURATION_MS / 2,
      });
      expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:01');

      if (control === 'button') {
        await fireEvent.click(playButton());
      } else {
        await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
      }
      expect(playButton().textContent?.trim()).toBe(messages.match.pause);
      expect(raf.pending()).toBe(1);
      raf.step(3000);
      await tick();
      raf.step(3000 + GOAL_REACTION_DURATION_MS / 2);
      await tick();
      expect(lastReaction()).toBeNull();
      expect(screen.getByTestId('match-progress').getAttribute('aria-valuenow')).toBe(
        '1000',
      );
      expect(raf.pending()).toBe(1);
    },
  );

  it('settles a full-time draw in stand_front without scheduling another RAF loop', async () => {
    runMatchMock.mockResolvedValue(sampleReplay(500));
    const raf = installRaf();
    renderScreen();
    await waitReady();

    raf.step(0);
    raf.step(500);
    await tick();

    expect(playButton().textContent?.trim()).toBe(messages.match.replay);
    expect(raf.pending()).toBe(0);
    const reaction = lastReaction();
    expect(reaction).toEqual({
      kind: 'fulltime',
      winnerTeam: null,
      elapsedMs: 0,
      durationMs: 0,
    });
    expect(resolvePlayerReaction(reaction ?? null, 0)?.pose).toBe('stand_front');
    expect(resolvePlayerReaction(reaction ?? null, 1)?.pose).toBe('stand_front');
  });

  it.each([
    { homeScore: 1, awayScore: 0, winnerTeam: 0 as const },
    { homeScore: 0, awayScore: 1, winnerTeam: 1 as const },
  ])(
    'runs the full-time win/loss reaction for $winnerTeam and stops RAF in the final pose',
    async ({ homeScore, awayScore, winnerTeam }) => {
      runMatchMock.mockResolvedValue(winnerReplay(500, homeScore, awayScore));
      const raf = installRaf();
      renderScreen();
      await waitReady();

      raf.step(0);
      raf.step(500);
      await tick();
      expect(playButton().textContent?.trim()).toBe(messages.match.replay);
      expect(raf.pending()).toBe(1);
      expect(lastReaction()).toEqual({
        kind: 'fulltime',
        winnerTeam,
        elapsedMs: 0,
        durationMs: FULLTIME_REACTION_DURATION_MS,
      });

      raf.step(500 + FULLTIME_REACTION_DURATION_MS / 2);
      await tick();
      expect(raf.pending()).toBe(1);
      expect(lastReaction()).toMatchObject({
        kind: 'fulltime',
        winnerTeam,
        elapsedMs: FULLTIME_REACTION_DURATION_MS / 2,
      });

      raf.step(500 + FULLTIME_REACTION_DURATION_MS);
      await tick();
      expect(raf.pending()).toBe(0);
      expect(lastReaction()).toEqual({
        kind: 'fulltime',
        winnerTeam,
        elapsedMs: FULLTIME_REACTION_DURATION_MS,
        durationMs: FULLTIME_REACTION_DURATION_MS,
      });
      const winnerPose = resolvePlayerReaction(lastReaction() ?? null, winnerTeam);
      const loserPose = resolvePlayerReaction(
        lastReaction() ?? null,
        winnerTeam === 0 ? 1 : 0,
      );
      expect(winnerPose).toEqual({ pose: 'celebrate', progress: 1 });
      expect(loserPose).toEqual({ pose: 'disappointed', progress: 1 });
    },
  );

  it.each(['button', 'space'] as const)(
    'restarts immediately during an active full-time reaction via %s, cancelling it and re-enabling goal triggers',
    async (control) => {
      runMatchMock.mockResolvedValue(goalAndWinnerReplay());
      const raf = installRaf();
      renderScreen();
      await waitReady();

      raf.step(0);
      raf.step(1000);
      await tick();
      raf.step(1000 + GOAL_REACTION_DURATION_MS);
      await tick();
      raf.step(1100 + GOAL_REACTION_DURATION_MS);
      await tick();
      raf.step(1600 + GOAL_REACTION_DURATION_MS);
      await tick();
      expect(playButton().textContent?.trim()).toBe(messages.match.replay);
      raf.step(1600 + GOAL_REACTION_DURATION_MS + FULLTIME_REACTION_DURATION_MS / 2);
      await tick();
      expect(lastReaction()).toMatchObject({
        kind: 'fulltime',
        winnerTeam: 0,
        elapsedMs: FULLTIME_REACTION_DURATION_MS / 2,
      });
      expect(raf.pending()).toBe(1);

      if (control === 'button') {
        await fireEvent.click(playButton());
      } else {
        await fireEvent.keyDown(window, { key: ' ', code: 'Space' });
      }
      await tick();
      expect(playButton().textContent?.trim()).toBe(messages.match.pause);
      expect(screen.getByTestId('match-clock').textContent?.trim()).toBe('00:00');
      expect(screen.getByTestId('match-score').textContent?.trim()).toBe('0 : 0');
      expect(lastReaction()).toBeNull();
      expect(raf.pending()).toBe(1);

      raf.step(5000);
      await tick();
      raf.step(5500);
      await tick();
      expect(lastReaction()).toEqual({
        kind: 'goal',
        scoringTeam: 0,
        elapsedMs: 0,
        durationMs: GOAL_REACTION_DURATION_MS,
      });
      expect(screen.getByTestId('match-score').textContent?.trim()).toBe('1 : 0');
    },
  );
});

describe('match playback performance', () => {
  let ctx: ReturnType<typeof createCanvasContext>;

  function steadyReplay(durationMs = 5000): MatchReplay {
    const replay = sampleReplay(durationMs);
    replay.events = [
      {
        kind: 'stats_snapshot',
        timestamp_ms: 0,
        team_stats: [{ score: 0 }, { score: 0 }],
      },
    ];
    return replay;
  }

  function stubViewport(width: number, height: number) {
    const rect = {
      x: 0,
      y: 0,
      width,
      height,
      top: 0,
      left: 0,
      right: width,
      bottom: height,
      toJSON: () => ({}),
    };
    const widthSpy = vi
      .spyOn(HTMLElement.prototype, 'clientWidth', 'get')
      .mockReturnValue(width);
    const heightSpy = vi
      .spyOn(HTMLElement.prototype, 'clientHeight', 'get')
      .mockReturnValue(height);
    const rectSpy = vi
      .spyOn(HTMLElement.prototype, 'getBoundingClientRect')
      .mockReturnValue(rect);
    return {
      resize(nextWidth: number, nextHeight: number) {
        widthSpy.mockReturnValue(nextWidth);
        heightSpy.mockReturnValue(nextHeight);
        rectSpy.mockReturnValue({
          ...rect,
          width: nextWidth,
          height: nextHeight,
          right: nextWidth,
          bottom: nextHeight,
        });
      },
    };
  }

  beforeEach(() => {
    runMatchMock.mockReset();
    renderMatchMock.mockClear();
    ctx = createCanvasContext();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      ctx as unknown as CanvasRenderingContext2D,
    );
    vi.stubGlobal('ResizeObserver', undefined);
    vi.stubGlobal('requestAnimationFrame', vi.fn());
    vi.stubGlobal('cancelAnimationFrame', vi.fn());
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it('passes the raw MatchReplay reference to renderMatch on initial draw and RAF ticks', async () => {
    const replay = steadyReplay();
    runMatchMock.mockResolvedValue(replay);
    const raf = installRaf();
    stubViewport(800, 600);
    renderScreen();
    await waitReady();

    const initialCall = renderMatchMock.mock.calls.at(-1);
    expect(initialCall?.[1].replay).toBe(replay);

    raf.step(0);
    raf.step(33);
    await tick();

    const tickCall = renderMatchMock.mock.calls.at(-1);
    expect(tickCall?.[1].replay).toBe(replay);
  });

  it('does not reassign canvas backing-store dimensions on steady-state RAF frames but does on viewport resize', async () => {
    const replay = steadyReplay();
    runMatchMock.mockResolvedValue(replay);
    const raf = installRaf();
    const viewport = stubViewport(800, 600);
    const widthSetter = vi.spyOn(HTMLCanvasElement.prototype, 'width', 'set');
    const heightSetter = vi.spyOn(HTMLCanvasElement.prototype, 'height', 'set');
    renderScreen();
    await waitReady();

    const canvas = screen.getByTestId('match-pitch-canvas') as HTMLCanvasElement;
    await waitFor(() => {
      expect(canvas.width).toBeGreaterThan(0);
    });
    const widthCallsAfterMount = widthSetter.mock.calls.length;
    const heightCallsAfterMount = heightSetter.mock.calls.length;

    let now = 0;
    for (let frameIndex = 0; frameIndex < 10; frameIndex += 1) {
      raf.step(now);
      now += 33;
      await tick();
    }
    expect(widthSetter).toHaveBeenCalledTimes(widthCallsAfterMount);
    expect(heightSetter).toHaveBeenCalledTimes(heightCallsAfterMount);

    viewport.resize(1200, 600);
    await fireEvent(window, new Event('resize'));
    await waitFor(() => {
      expect(canvas.width).toBeGreaterThan(0);
    });
    await tick();
    expect(widthSetter.mock.calls.length).toBeGreaterThan(widthCallsAfterMount);
  });
});

describe('match pitch cues toggle', () => {
  let ctx: ReturnType<typeof createCanvasContext>;

  function quietReplay(durationMs = 5000): MatchReplay {
    const replay = sampleReplay(durationMs);
    replay.events = [
      {
        kind: 'stats_snapshot',
        timestamp_ms: 0,
        team_stats: [{ score: 0 }, { score: 0 }],
      },
    ];
    return replay;
  }

  function lastRenderOptions():
    | { showCues?: boolean; playTimeMs?: number }
    | undefined {
    const calls = renderMatchMock.mock.calls;
    return calls[calls.length - 1]?.[1] as
      | { showCues?: boolean; playTimeMs?: number }
      | undefined;
  }

  function cuesToggle(): HTMLInputElement {
    return screen.getByTestId('match-cues-toggle') as HTMLInputElement;
  }

  beforeEach(() => {
    runMatchMock.mockReset();
    renderMatchMock.mockClear();
    ctx = createCanvasContext();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      ctx as unknown as CanvasRenderingContext2D,
    );
    vi.stubGlobal('ResizeObserver', undefined);
    vi.stubGlobal('requestAnimationFrame', vi.fn());
    vi.stubGlobal('cancelAnimationFrame', vi.fn());
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it('renders one unchecked pitch-cues checkbox in match-controls with localized label', async () => {
    runMatchMock.mockResolvedValue(quietReplay());
    renderScreen();
    await waitReady();

    const controls = screen.getByTestId('match-controls');
    const toggle = within(controls).getByTestId(
      'match-cues-toggle',
    ) as HTMLInputElement;
    expect(toggle).toBeInstanceOf(HTMLInputElement);
    expect(toggle.type).toBe('checkbox');
    expect(toggle.checked).toBe(false);
    expect(cuesToggle()).toBe(toggle);
    expect(within(controls).getAllByRole('checkbox')).toEqual([toggle]);
    expect(messages.match.cuesToggle).toBe('Решения');
    expect(controls.textContent).toContain(messages.match.cuesToggle);
    expect(lastRenderOptions()?.showCues).toBe(false);
  });

  it.each(['playing', 'paused'] as const)(
    'toggles pitch cues immediately while %s without re-running simulation',
    async (state) => {
      runMatchMock.mockResolvedValue(quietReplay());
      const raf = installRaf();
      renderScreen();
      await waitReady();

      expect(playButton().textContent?.trim()).toBe(messages.match.pause);
      raf.step(0);
      raf.step(250);
      await tick();
      if (state === 'paused') {
        await fireEvent.click(playButton());
        await tick();
        expect(playButton().textContent?.trim()).toBe(messages.match.resume);
      }

      const callsBefore = runMatchMock.mock.calls.length;
      const renderCallsBefore = renderMatchMock.mock.calls.length;
      const clockBefore = screen.getByTestId('match-clock').textContent;
      const progressBefore = screen
        .getByTestId('match-progress')
        .getAttribute('aria-valuenow');
      const playTimeBefore = lastRenderOptions()?.playTimeMs;
      expect(lastRenderOptions()?.showCues).toBe(false);

      const toggle = cuesToggle();

      await fireEvent.click(toggle);
      await tick();
      expect(toggle.checked).toBe(true);
      expect(lastRenderOptions()?.showCues).toBe(true);
      expect(renderMatchMock.mock.calls.length).toBeGreaterThan(
        renderCallsBefore,
      );
      expect(runMatchMock).toHaveBeenCalledTimes(callsBefore);
      expect(screen.getByTestId('match-clock').textContent).toBe(clockBefore);
      expect(
        screen.getByTestId('match-progress').getAttribute('aria-valuenow'),
      ).toBe(progressBefore);
      expect(lastRenderOptions()?.playTimeMs).toBe(playTimeBefore);

      await fireEvent.click(toggle);
      await tick();
      expect(toggle.checked).toBe(false);
      expect(lastRenderOptions()?.showCues).toBe(false);
      expect(runMatchMock).toHaveBeenCalledTimes(callsBefore);
      expect(screen.getByTestId('match-clock').textContent).toBe(clockBefore);
      expect(lastRenderOptions()?.playTimeMs).toBe(playTimeBefore);
    },
  );
});
