import { fireEvent, render, screen } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PlayerTasks, TeamDetails, TeamPlayer } from '../api/types';
import { messages } from '../i18n';
import {
  ON_BALL_REQUIRED_KEYS,
  PITCH_MODES,
  SET_PIECE_KEYS,
  formatGridCell,
  type PitchMode,
  type PitchModeId,
} from '../editor/pitchModel';
import { cellToPx, computePitchMetrics } from '../editor/pitchRenderer';
import TacticalPitchPane from './TacticalPitchPane.svelte';

function makeTasks(): PlayerTasks {
  const code = { kind: 'code' as const, code: 'decision: stop' };
  return {
    i_have_ball: code,
    ball_is_free: code,
    team_has_ball: code,
    opponent_has_ball: code,
    i_have_set_piece: code,
    team_has_set_piece: code,
    opponent_has_set_piece: code,
  };
}

function makePlayers(): TeamPlayer[] {
  return Array.from({ length: 11 }, (_, index) => {
    const number = index + 1;
    return {
      number,
      name: `Player ${number}`,
      static_attributes: {
        reaction_rate: 50,
        speed_rate: 50,
        tackle_rate: 50,
        shot_power: 50,
        shot_accuracy: 50,
      },
      play_positions: {
        basic: formatGridCell({ c: number, r: number + 2 }),
        attack: formatGridCell({ c: number + 11, r: number + 20 }),
        defence: formatGridCell({ c: number, r: number }),
      },
      set_piece_positions: Object.fromEntries(
        SET_PIECE_KEYS.map((key) => [
          key,
          (ON_BALL_REQUIRED_KEYS as readonly string[]).includes(key) &&
          number === 1
            ? 'on_ball'
            : formatGridCell({ c: number + 1, r: number + 10 }),
        ]),
      ),
      tasks: makeTasks(),
    };
  });
}

function makeTeam(): TeamDetails {
  return {
    team_id: 'arsenal',
    display_name: 'Arsenal',
    skill_budget: 500,
    players: makePlayers(),
  };
}

function createCanvasContext() {
  return {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 1,
    font: '',
    textAlign: '',
    textBaseline: '',
    fillRect: vi.fn(),
    strokeRect: vi.fn(),
    clearRect: vi.fn(),
    beginPath: vi.fn(),
    closePath: vi.fn(),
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
  } as unknown as CanvasRenderingContext2D;
}

function installLayoutMock() {
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
    createCanvasContext(),
  );
  vi.stubGlobal('ResizeObserver', undefined);
  vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(400);
  vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(620);
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
    x: 0,
    y: 0,
    width: 400,
    height: 620,
    top: 0,
    left: 0,
    right: 400,
    bottom: 620,
    toJSON: () => ({}),
  } as DOMRect);
}

function baseProps(overrides: Record<string, unknown> = {}) {
  return {
    team: makeTeam(),
    selectedPlayerNumber: 1,
    onSelectPlayer: vi.fn(),
    onPositionsPreview: vi.fn(),
    onPositionsCommit: vi.fn(),
    ...overrides,
  };
}

function metrics() {
  const result = computePitchMetrics(400, 620, 1);
  if (!result) {
    throw new Error('Expected metrics');
  }
  return result;
}

async function pointerAt(
  target: Element,
  type: 'pointerDown' | 'pointerMove' | 'pointerUp' | 'pointerCancel',
  cell: { c: number; r: number },
) {
  const point = cellToPx(metrics(), cell.c, cell.r);
  await fireEvent[type](target, {
    clientX: point.x,
    clientY: point.y,
    pointerId: 1,
  });
  await tick();
}

describe('TacticalPitchPane', () => {
  beforeEach(() => {
    installLayoutMock();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it('renders all 10 mode buttons in play and set-piece groups and switches modes', async () => {
    const props = baseProps();
    const view = render(TacticalPitchPane, props);

    expect(screen.getByTestId('pitch-mode-bar')).toBeTruthy();
    const playGroup = screen.getByTestId('pitch-mode-group-play');
    const setPieceGroup = screen.getByTestId('pitch-mode-group-setpiece');
    expect(playGroup.querySelectorAll('button')).toHaveLength(2);
    expect(setPieceGroup.querySelectorAll('button')).toHaveLength(8);
    expect(playGroup.querySelectorAll('button')[0].textContent?.trim()).toBe(
      messages.editor.pitch.modes.play_attack,
    );
    expect(playGroup.querySelectorAll('button')[1].textContent?.trim()).toBe(
      messages.editor.pitch.modes.play_defence,
    );
    for (const mode of PITCH_MODES) {
      expect(screen.getByTestId(`pitch-mode-${mode.id}`)).toBeTruthy();
    }

    const attackButton = screen.getByTestId('pitch-mode-play_attack');
    expect(attackButton.getAttribute('aria-pressed')).toBe('true');
    expect(screen.getByTestId('pitch-legend').textContent).toContain(
      messages.editor.pitch.legendBase,
    );
    expect(screen.getByTestId('pitch-legend').textContent).toContain(
      messages.editor.pitch.legendAttack,
    );
    expect(screen.queryByTestId('pitch-taker-slot')).toBeNull();
    expect(screen.queryByTestId('pitch-opp-caption')).toBeNull();

    await fireEvent.click(screen.getByTestId('pitch-mode-play_defence'));
    expect(
      screen.getByTestId('pitch-mode-play_defence').getAttribute('aria-pressed'),
    ).toBe('true');
    expect(screen.getByTestId('pitch-legend').textContent).toContain(
      messages.editor.pitch.legendDefence,
    );

    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));
    expect(screen.getByTestId('pitch-taker-slot')).toBeTruthy();
    expect(screen.queryByTestId('pitch-legend')).toBeNull();
    expect(screen.queryByTestId('pitch-opp-caption')).toBeNull();
    expect(screen.getByTestId('pitch-taker-badge').textContent).toContain(
      messages.editor.pitch.takerBadge(1),
    );
    expect(
      screen.getByTestId('tactical-pitch-canvas').getAttribute('data-pitch-mode'),
    ).toBe('kick_off_own');

    await fireEvent.click(screen.getByTestId('pitch-mode-corner_opp_left'));
    expect(screen.getByTestId('pitch-opp-caption').textContent?.trim()).toBe(
      messages.editor.pitch.oppSetPieceCaption,
    );
    expect(screen.queryByTestId('pitch-taker-slot')).toBeNull();
    expect(screen.queryByTestId('pitch-legend')).toBeNull();
    view.unmount();
  });

  it('selects a player on pointer click and keeps the fixed bottom bar present across modes', async () => {
    const props = baseProps({ selectedPlayerNumber: 5 });
    const view = render(TacticalPitchPane, props);
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await pointerAt(canvas, 'pointerDown', { c: 2, r: 4 });
    await pointerAt(canvas, 'pointerUp', { c: 2, r: 4 });

    expect(props.onSelectPlayer).toHaveBeenCalledWith(2);
    expect(canvas.getAttribute('data-selected-player')).toBe('5');

    const bottomBar = screen.getByTestId('pitch-bottom-bar');
    expect(bottomBar.parentElement).toBe(
      screen.getByTestId('tactical-pitch-pane'),
    );
    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));
    expect(screen.getByTestId('pitch-bottom-bar')).toBe(bottomBar);
    await fireEvent.click(screen.getByTestId('pitch-mode-goal_kick_opp'));
    expect(screen.getByTestId('pitch-bottom-bar')).toBe(bottomBar);
    view.unmount();
  });

  it.each(['pointerUp', 'pointerCancel'] as const)(
    'previews a marker drag live and commits once on %s',
    async (endEvent) => {
      const props = baseProps({ selectedPlayerNumber: 1 });
      const view = render(TacticalPitchPane, props);
      const canvas = screen.getByTestId('tactical-pitch-canvas');

      await pointerAt(canvas, 'pointerDown', { c: 3, r: 5 });
      expect(props.onSelectPlayer).toHaveBeenCalledWith(3);
      expect(props.onPositionsPreview).not.toHaveBeenCalled();
      expect(props.onPositionsCommit).not.toHaveBeenCalled();

      await pointerAt(canvas, 'pointerMove', { c: 7, r: 20 });
      expect(props.onPositionsPreview).toHaveBeenCalledTimes(1);
      expect(props.onPositionsCommit).not.toHaveBeenCalled();
      const previewed = props.onPositionsPreview.mock.calls[0][0] as TeamDetails;
      const delayedPlayer = previewed.players.find((candidate) => candidate.number === 3)!;
      expect(delayedPlayer.play_positions.basic).toBe('G20');

      await pointerAt(canvas, endEvent, { c: 7, r: 20 });
      expect(props.onPositionsCommit).toHaveBeenCalledTimes(1);
      const committed = props.onPositionsCommit.mock.calls[0][0] as TeamDetails;
      expect(
        committed.players.find((candidate) => candidate.number === 3)!.play_positions
          .basic,
      ).toBe('G20');

      await pointerAt(canvas, 'pointerMove', { c: 8, r: 21 });
      expect(props.onPositionsPreview).toHaveBeenCalledTimes(1);
      expect(props.onPositionsCommit).toHaveBeenCalledTimes(1);
      view.unmount();
    },
  );

  it('drags a separated shifted ghost marker in paired play modes', async () => {
    const props = baseProps({ selectedPlayerNumber: 1 });
    const view = render(TacticalPitchPane, props);
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await fireEvent.click(screen.getByTestId('pitch-mode-play_attack'));
    await pointerAt(canvas, 'pointerDown', { c: 14, r: 23 });
    await pointerAt(canvas, 'pointerMove', { c: 10, r: 30 });

    expect(props.onPositionsPreview).toHaveBeenCalledTimes(1);
    expect(props.onPositionsCommit).not.toHaveBeenCalled();
    const updated = props.onPositionsPreview.mock.calls[0][0] as TeamDetails;
    const player = updated.players.find((candidate) => candidate.number === 3)!;
    expect(player.play_positions.attack).toBe('J30');
    expect(player.play_positions.basic).toBe('C5');

    await pointerAt(canvas, 'pointerUp', { c: 10, r: 30 });
    expect(props.onPositionsCommit).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('clicking the taker badge selects the taker and disables assignment when the taker is selected', async () => {
    const props = baseProps({ selectedPlayerNumber: 9 });
    const view = render(TacticalPitchPane, props);
    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));

    const assignButton = screen.getByTestId(
      'pitch-assign-taker-btn',
    ) as HTMLButtonElement;
    expect(assignButton.disabled).toBe(false);
    expect(assignButton.textContent?.trim()).toBe(
      messages.editor.pitch.assignTaker(9),
    );

    await fireEvent.click(screen.getByTestId('pitch-taker-badge'));
    expect(props.onSelectPlayer).toHaveBeenCalledWith(1);

    await view.rerender({
      ...props,
      selectedPlayerNumber: 1,
    });
    expect(assignButton.disabled).toBe(true);
    expect(assignButton.textContent?.trim()).toBe(
      messages.editor.pitch.assignTaker(1),
    );
    view.unmount();
  });

  it('assigns the selected player as taker, swaps roles on the freed cell, and emits TeamDetails', async () => {
    const props = baseProps({ selectedPlayerNumber: 9 });
    const view = render(TacticalPitchPane, props);
    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));

    await fireEvent.click(screen.getByTestId('pitch-assign-taker-btn'));

    expect(props.onPositionsCommit).toHaveBeenCalledTimes(1);
    const updated = props.onPositionsCommit.mock.calls[0][0] as TeamDetails;
    expect(
      updated.players.find((player) => player.number === 9)!
        .set_piece_positions['kick off own'],
    ).toBe('on_ball');
    expect(
      updated.players.find((player) => player.number === 1)!
        .set_piece_positions['kick off own'],
    ).toBe('J19');
    expect(
      props.team.players.find((player) => player.number === 9)!
        .set_piece_positions['kick off own'],
    ).toBe('J19');
    view.unmount();
  });

});

describe('TacticalPitchPane extended coverage', () => {
  beforeEach(() => {
    installLayoutMock();
  });

  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  const modeCases = PITCH_MODES.map(
    (mode) => [mode.id, mode] as [PitchModeId, PitchMode],
  );

  it.each(modeCases)(
    'switching to %s updates the active button and bottom bar variant',
    async (_id, mode) => {
      const props = baseProps();
      const view = render(TacticalPitchPane, props);
      const bottomBar = screen.getByTestId('pitch-bottom-bar');

      await fireEvent.click(screen.getByTestId(`pitch-mode-${mode.id}`));

      expect(
        screen.getByTestId(`pitch-mode-${mode.id}`).getAttribute('aria-pressed'),
      ).toBe('true');
      expect(
        screen.getByTestId('tactical-pitch-pane').getAttribute('data-pitch-mode'),
      ).toBe(mode.id);
      expect(screen.getByTestId('pitch-bottom-bar')).toBe(bottomBar);

      if (mode.kind === 'pair') {
        expect(screen.getByTestId('pitch-legend').textContent).toContain(
          mode.tone === 'attack'
            ? messages.editor.pitch.legendAttack
            : messages.editor.pitch.legendDefence,
        );
        expect(screen.queryByTestId('pitch-taker-slot')).toBeNull();
        expect(screen.queryByTestId('pitch-opp-caption')).toBeNull();
      } else if (mode.requiresOnBall) {
        expect(screen.getByTestId('pitch-taker-slot')).toBeTruthy();
        expect(screen.getByTestId('pitch-taker-badge').textContent).toContain(
          messages.editor.pitch.takerBadge(1),
        );
        expect(screen.queryByTestId('pitch-legend')).toBeNull();
        expect(screen.queryByTestId('pitch-opp-caption')).toBeNull();
      } else {
        expect(screen.getByTestId('pitch-opp-caption').textContent?.trim()).toBe(
          messages.editor.pitch.oppSetPieceCaption,
        );
        expect(screen.queryByTestId('pitch-taker-slot')).toBeNull();
        expect(screen.queryByTestId('pitch-legend')).toBeNull();
      }
      view.unmount();
    },
  );

  it('drags a positional marker in a set-piece mode and keeps the on_ball taker off the canvas', async () => {
    const props = baseProps({ selectedPlayerNumber: 1 });
    const view = render(TacticalPitchPane, props);
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));
    await pointerAt(canvas, 'pointerDown', { c: 3, r: 12 });
    expect(props.onSelectPlayer).toHaveBeenCalledWith(2);
    await pointerAt(canvas, 'pointerMove', { c: 6, r: 15 });

    expect(props.onPositionsPreview).toHaveBeenCalledTimes(1);
    expect(props.onPositionsCommit).not.toHaveBeenCalled();
    const updated = props.onPositionsPreview.mock.calls[0][0] as TeamDetails;
    expect(
      updated.players.find((player) => player.number === 2)!
        .set_piece_positions['kick off own'],
    ).toBe('F15');
    expect(
      updated.players.find((player) => player.number === 1)!
        .set_piece_positions['kick off own'],
    ).toBe('on_ball');
    await pointerAt(canvas, 'pointerUp', { c: 6, r: 15 });

    props.onSelectPlayer.mockClear();
    props.onPositionsPreview.mockClear();
    props.onPositionsCommit.mockClear();
    await fireEvent.click(screen.getByTestId('pitch-taker-badge'));
    expect(props.onSelectPlayer).toHaveBeenCalledWith(1);

    const empty = { c: 23, r: 37 };
    await pointerAt(canvas, 'pointerDown', empty);
    expect(props.onSelectPlayer).toHaveBeenCalledTimes(1);
    await pointerAt(canvas, 'pointerMove', empty);
    expect(props.onPositionsPreview).not.toHaveBeenCalled();
    expect(props.onPositionsCommit).not.toHaveBeenCalled();
    await pointerAt(canvas, 'pointerUp', empty);
    view.unmount();
  });

  it('handles pointer misses, hover-only movement, and pointer leave without emitting changes', async () => {
    const props = baseProps({ selectedPlayerNumber: 1 });
    const view = render(TacticalPitchPane, props);
    const canvas = screen.getByTestId('tactical-pitch-canvas');

    await pointerAt(canvas, 'pointerDown', { c: 23, r: 37 });
    expect(props.onSelectPlayer).not.toHaveBeenCalled();
    await pointerAt(canvas, 'pointerMove', { c: 12, r: 20 });
    expect(props.onPositionsPreview).not.toHaveBeenCalled();
    expect(props.onPositionsCommit).not.toHaveBeenCalled();
    await fireEvent.pointerLeave(canvas);
    await tick();

    expect(props.onSelectPlayer).not.toHaveBeenCalled();
    expect(props.onPositionsCommit).not.toHaveBeenCalled();
    view.unmount();
  });

  it('does not emit positions for a same-cell drag and captures/releases the pointer', async () => {
    const props = baseProps({ selectedPlayerNumber: 1 });
    const view = render(TacticalPitchPane, props);
    const canvas = screen.getByTestId('tactical-pitch-canvas');
    const setCapture = vi.fn();
    const releaseCapture = vi.fn();
    Object.defineProperty(canvas, 'setPointerCapture', {
      configurable: true,
      value: setCapture,
    });
    Object.defineProperty(canvas, 'releasePointerCapture', {
      configurable: true,
      value: releaseCapture,
    });

    await pointerAt(canvas, 'pointerDown', { c: 2, r: 4 });
    await pointerAt(canvas, 'pointerMove', { c: 2, r: 4 });
    expect(props.onPositionsPreview).not.toHaveBeenCalled();
    expect(props.onPositionsCommit).not.toHaveBeenCalled();
    await pointerAt(canvas, 'pointerUp', { c: 2, r: 4 });
    expect(props.onPositionsCommit).not.toHaveBeenCalled();

    expect(setCapture).toHaveBeenCalledTimes(1);
    expect(releaseCapture).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('keeps dragging functional when pointer capture methods throw', async () => {
    const props = baseProps({ selectedPlayerNumber: 1 });
    const view = render(TacticalPitchPane, props);
    const canvas = screen.getByTestId('tactical-pitch-canvas');
    Object.defineProperty(canvas, 'setPointerCapture', {
      configurable: true,
      value: () => {
        throw new Error('no capture');
      },
    });
    Object.defineProperty(canvas, 'releasePointerCapture', {
      configurable: true,
      value: () => {
        throw new Error('no release');
      },
    });

    await pointerAt(canvas, 'pointerDown', { c: 2, r: 4 });
    await pointerAt(canvas, 'pointerMove', { c: 5, r: 4 });
    expect(props.onPositionsPreview).toHaveBeenCalledTimes(1);
    expect(props.onPositionsCommit).not.toHaveBeenCalled();
    await pointerAt(canvas, 'pointerUp', { c: 5, r: 4 });
    expect(props.onPositionsCommit).toHaveBeenCalledTimes(1);
    view.unmount();
  });

  it('renders disabled taker controls when an own set-piece has no on_ball player', async () => {
    const team = makeTeam();
    team.players[0].set_piece_positions['kick off own'] = 'B5';
    const props = baseProps({ team });
    const view = render(TacticalPitchPane, props);

    await fireEvent.click(screen.getByTestId('pitch-mode-kick_off_own'));

    const badge = screen.getByTestId(
      'pitch-taker-badge',
    ) as HTMLButtonElement;
    const assign = screen.getByTestId(
      'pitch-assign-taker-btn',
    ) as HTMLButtonElement;
    expect(badge.disabled).toBe(true);
    expect(assign.disabled).toBe(true);
    expect(badge.textContent).toContain(messages.editor.pitch.takerBadge(0));
    await fireEvent.click(badge);
    expect(props.onSelectPlayer).not.toHaveBeenCalled();
    view.unmount();
  });

  it('re-measures and redraws the canvas on ResizeObserver and window resize', async () => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(
      createCanvasContext(),
    );
    let width = 400;
    let height = 620;
    vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockImplementation(
      () => width,
    );
    vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockImplementation(
      () => height,
    );
    vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(
      () =>
        ({
          x: 0,
          y: 0,
          width,
          height,
          top: 0,
          left: 0,
          right: width,
          bottom: height,
          toJSON: () => ({}),
        }) as DOMRect,
    );

    let resizeCallback: ResizeObserverCallback | null = null;
    const observe = vi.fn();
    const disconnect = vi.fn();
    class MockResizeObserver {
      constructor(callback: ResizeObserverCallback) {
        resizeCallback = callback;
      }
      observe = observe;
      unobserve = vi.fn();
      disconnect = disconnect;
    }
    vi.stubGlobal('ResizeObserver', MockResizeObserver);

    const view = render(TacticalPitchPane, baseProps());
    const canvas = screen.getByTestId(
      'tactical-pitch-canvas',
    ) as HTMLCanvasElement;
    expect(observe).toHaveBeenCalledTimes(1);

    const initialMetrics = computePitchMetrics(400, 620, 1)!;
    await tick();
    expect(canvas.getAttribute('data-pitch-cell')).toBe(
      String(initialMetrics.cell),
    );

    width = 320;
    height = 500;
    resizeCallback!(
      [] as unknown as ResizeObserverEntry[],
      {} as ResizeObserver,
    );
    await tick();
    const resizedMetrics = computePitchMetrics(320, 500, 1)!;
    expect(canvas.getAttribute('data-pitch-cell')).toBe(
      String(resizedMetrics.cell),
    );
    expect(canvas.width).toBe(resizedMetrics.width);
    expect(canvas.height).toBe(resizedMetrics.height);

    width = 280;
    height = 460;
    await fireEvent(window, new Event('resize'));
    await tick();
    const windowResizedMetrics = computePitchMetrics(280, 460, 1)!;
    expect(canvas.getAttribute('data-pitch-cell')).toBe(
      String(windowResizedMetrics.cell),
    );
    expect(canvas.width).toBe(windowResizedMetrics.width);
    expect(canvas.height).toBe(windowResizedMetrics.height);

    view.unmount();
    expect(disconnect).toHaveBeenCalledTimes(1);
  });
});
