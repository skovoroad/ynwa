import { afterEach, describe, expect, it, vi } from 'vitest';
import type { MatchReplay } from '../src/api/types';

function sampleReplay(): MatchReplay {
  return {
    header: {
      width_cm: 6800,
      length_cm: 10500,
      sample_rate_hz: 60,
      duration_ms: 60_000,
      teams: [
        { team_id: 'home', display_name: 'Home' },
        { team_id: 'away', display_name: 'Away' },
      ],
      players: [{ team_index: 0, number: 9, name: 'Striker' }],
      zones: [],
    },
    frames: [
      {
        timestamp_ms: 0,
        players: [{ x_cm: 3400, z_cm: 5250 }],
        ball: { x_cm: 3400, y_cm: 0, z_cm: 5250 },
        ball_owner: null,
      },
      {
        timestamp_ms: 60_000,
        players: [{ x_cm: 3500, z_cm: 5350 }],
        ball: { x_cm: 3500, y_cm: 0, z_cm: 5350 },
        ball_owner: null,
      },
    ],
    events: [],
  };
}

function dispatchKey(key: string, code: string): void {
  window.dispatchEvent(
    new KeyboardEvent('keydown', {
      key,
      code,
      bubbles: true,
      cancelable: true,
    }),
  );
}

function testId<T extends Element>(id: string): T {
  const element = document.querySelector<T>(`[data-testid="${id}"]`);
  expect(element, id).not.toBeNull();
  return element as T;
}

afterEach(() => {
  document.body.innerHTML = '';
  document.head.innerHTML = '';
  vi.unstubAllGlobals();
});

describe('dev replay viewer shell', () => {
  it('mounts from #replay-data with minimal controls and no score panels', async () => {
    vi.resetModules();
    vi.stubGlobal('requestAnimationFrame', vi.fn(() => 1));
    vi.stubGlobal('cancelAnimationFrame', vi.fn());

    const data = document.createElement('script');
    data.id = 'replay-data';
    data.type = 'application/json';
    data.textContent = JSON.stringify(sampleReplay());
    document.body.appendChild(data);

    await import('./main');
    document.dispatchEvent(new Event('DOMContentLoaded'));

    const viewer = testId<HTMLElement>('replay-viewer');
    expect(viewer.children).toHaveLength(2);
    const playButton = testId<HTMLButtonElement>('replay-play-btn');
    const scrubber = testId<HTMLInputElement>('replay-scrubber');
    const clock = testId<HTMLElement>('replay-clock');
    const speedDown = testId<HTMLButtonElement>('replay-speed-down');
    const speedUp = testId<HTMLButtonElement>('replay-speed-up');
    const speedValue = testId<HTMLElement>('replay-speed-value');
    const cuesToggle = testId<HTMLInputElement>('replay-cues-toggle');

    expect(playButton.textContent).toBe('Play');
    expect(cuesToggle.checked).toBe(false);
    expect(clock.textContent).toBe('0.0s / 60.0s');
    expect(scrubber.value).toBe('0');
    expect(speedValue.textContent).toBe('1x');

    dispatchKey('ArrowRight', 'ArrowRight');
    expect(clock.textContent).toBe('60.0s / 60.0s');
    expect(playButton.textContent).toBe('Replay');
    dispatchKey('ArrowLeft', 'ArrowLeft');
    expect(clock.textContent).toBe('0.0s / 60.0s');
    expect(playButton.textContent).toBe('Play');

    scrubber.value = '30000';
    scrubber.dispatchEvent(new Event('input', { bubbles: true }));
    expect(clock.textContent).toBe('30.0s / 60.0s');

    dispatchKey(' ', 'Space');
    expect(playButton.textContent).toBe('Pause');
    dispatchKey('ArrowRight', 'ArrowRight');
    expect(clock.textContent).toBe('32.0s / 60.0s');
    dispatchKey('ArrowLeft', 'ArrowLeft');
    expect(clock.textContent).toBe('30.0s / 60.0s');
    dispatchKey(' ', 'Space');
    expect(playButton.textContent).toBe('Play');

    playButton.click();
    expect(playButton.textContent).toBe('Pause');
    playButton.click();
    expect(playButton.textContent).toBe('Play');

    speedUp.click();
    expect(speedValue.textContent).toBe('2x');
    dispatchKey('-', 'Minus');
    expect(speedValue.textContent).toBe('1x');
    dispatchKey('+', 'Equal');
    expect(speedValue.textContent).toBe('2x');
    speedDown.click();
    expect(speedValue.textContent).toBe('1x');

    cuesToggle.checked = true;
    cuesToggle.dispatchEvent(new Event('change', { bubbles: true }));
    dispatchKey(' ', 'Space');
    dispatchKey(' ', 'Space');
    expect(cuesToggle.checked).toBe(true);

    expect(document.querySelector('[data-testid="match-scoreboard"]')).toBeNull();
    expect(document.querySelector('[data-testid="match-sidebar"]')).toBeNull();
    expect(
      document.querySelector('[data-testid="match-fulltime-badge"]'),
    ).toBeNull();
  });
});
