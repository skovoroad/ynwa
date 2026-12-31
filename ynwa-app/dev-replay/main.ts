import type { MatchReplay } from '../src/api/types';
import { computePitchSize, type PitchSize } from '../src/match/layout';
import { sampleReplayAt } from '../src/match/replay';
import { renderMatch } from '../src/match/renderer2d';
import {
  advanceLinearTime,
  decreaseSpeed,
  DEFAULT_SPEED,
  formatSeconds,
  increaseSpeed,
  jumpTime,
  stepFrame,
} from './controller';

const VIEWER_STYLES = `
  html, body {
    margin: 0;
    height: 100%;
    background: #08131f;
    color: #e6edf3;
    font-family: system-ui, -apple-system, sans-serif;
    overflow: hidden;
  }
  .replay-viewer {
    display: flex;
    flex-direction: column;
    width: 100vw;
    height: 100vh;
  }
  .replay-stage {
    flex: 1 1 auto;
    min-height: 0;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .replay-pitch {
    display: block;
  }
  .replay-controls {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    padding: 8px 12px;
    background: #0d1b2a;
    border-top: 1px solid rgba(255, 255, 255, 0.12);
  }
  .replay-controls button {
    min-width: 32px;
    padding: 5px 10px;
    border: 1px solid rgba(255, 255, 255, 0.25);
    border-radius: 4px;
    background: #16324a;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .replay-controls button:hover {
    background: #1f4360;
  }
  .replay-scrubber {
    flex: 1 1 200px;
    min-width: 120px;
  }
  .replay-clock,
  .replay-speed-value {
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .replay-cues {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
  }
`;

function readReplay(): MatchReplay {
  const dataElement = document.getElementById('replay-data');
  if (!dataElement) {
    throw new Error('Missing #replay-data element');
  }
  return JSON.parse(dataElement.textContent ?? '') as MatchReplay;
}

function createStyleElement(): void {
  const style = document.createElement('style');
  style.textContent = VIEWER_STYLES;
  document.head.appendChild(style);
}

function createButton(
  testId: string,
  label: string,
  parent: HTMLElement,
): HTMLButtonElement {
  const button = document.createElement('button');
  button.type = 'button';
  button.dataset.testid = testId;
  button.textContent = label;
  parent.appendChild(button);
  return button;
}

function start(): void {
  const replay = readReplay();
  const durationMs = replay.header.duration_ms;

  createStyleElement();

  const viewer = document.createElement('div');
  viewer.className = 'replay-viewer';
  viewer.dataset.testid = 'replay-viewer';

  const stage = document.createElement('div');
  stage.className = 'replay-stage';
  stage.dataset.testid = 'replay-stage';
  const canvas = document.createElement('canvas');
  canvas.className = 'replay-pitch';
  canvas.dataset.testid = 'replay-pitch';
  stage.appendChild(canvas);

  const controls = document.createElement('div');
  controls.className = 'replay-controls';
  controls.dataset.testid = 'replay-controls';

  const playButton = createButton(
    'replay-play-btn',
    'Play',
    controls,
  );

  const scrubber = document.createElement('input');
  scrubber.type = 'range';
  scrubber.className = 'replay-scrubber';
  scrubber.dataset.testid = 'replay-scrubber';
  scrubber.min = '0';
  scrubber.max = String(durationMs);
  scrubber.step = '1';
  scrubber.value = '0';
  controls.appendChild(scrubber);

  const clock = document.createElement('span');
  clock.className = 'replay-clock';
  clock.dataset.testid = 'replay-clock';
  controls.appendChild(clock);

  const speedDownButton = createButton(
    'replay-speed-down',
    '-',
    controls,
  );
  const speedValue = document.createElement('span');
  speedValue.className = 'replay-speed-value';
  speedValue.dataset.testid = 'replay-speed-value';
  controls.appendChild(speedValue);
  const speedUpButton = createButton('replay-speed-up', '+', controls);

  const cuesLabel = document.createElement('label');
  cuesLabel.className = 'replay-cues';
  const cuesToggle = document.createElement('input');
  cuesToggle.type = 'checkbox';
  cuesToggle.dataset.testid = 'replay-cues-toggle';
  const cuesText = document.createElement('span');
  cuesText.textContent = 'Cues';
  cuesLabel.append(cuesToggle, cuesText);
  controls.appendChild(cuesLabel);

  viewer.append(stage, controls);
  document.body.appendChild(viewer);

  let playTimeMs = 0;
  let speed = DEFAULT_SPEED;
  let showCues = false;
  let playing = false;
  let rafId: number | null = null;
  let lastFrameTime: number | null = null;
  let pitchSize: PitchSize = computePitchSize(
    0,
    0,
    replay.header.width_cm,
    replay.header.length_cm,
  );

  function measure(): void {
    const rect = stage.getBoundingClientRect();
    const availableWidth =
      stage.clientWidth || rect.width || window.innerWidth;
    const availableHeight =
      stage.clientHeight || rect.height || window.innerHeight;
    pitchSize = computePitchSize(
      availableWidth,
      availableHeight,
      replay.header.width_cm,
      replay.header.length_cm,
    );
  }

  function draw(): void {
    const ctx = canvas.getContext('2d');
    const dpr = window.devicePixelRatio || 1;
    const targetWidth = Math.max(0, Math.round(pitchSize.width * dpr));
    const targetHeight = Math.max(0, Math.round(pitchSize.height * dpr));
    if (canvas.width !== targetWidth || canvas.height !== targetHeight) {
      canvas.width = targetWidth;
      canvas.height = targetHeight;
    }
    canvas.style.width = `${pitchSize.width}px`;
    canvas.style.height = `${pitchSize.height}px`;
    if (!ctx) {
      return;
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const frame = sampleReplayAt(replay, playTimeMs);
    renderMatch(ctx, {
      replay,
      frame,
      size: pitchSize,
      playTimeMs,
      showCues,
      dpr,
    });
  }

  function syncControls(): void {
    if (playing) {
      playButton.textContent = 'Pause';
    } else if (durationMs > 0 && playTimeMs >= durationMs) {
      playButton.textContent = 'Replay';
    } else {
      playButton.textContent = 'Play';
    }
    scrubber.value = String(Math.round(playTimeMs));
    clock.textContent = `${formatSeconds(playTimeMs)} / ${formatSeconds(durationMs)}`;
    speedValue.textContent = `${speed}x`;
    cuesToggle.checked = showCues;
  }

  function refresh(): void {
    syncControls();
    draw();
  }

  function stopAnimation(): void {
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
    lastFrameTime = null;
  }

  function tick(now: number): void {
    rafId = null;
    if (!playing) {
      return;
    }
    if (lastFrameTime === null) {
      lastFrameTime = now;
    }
    const deltaMs = Math.max(0, now - lastFrameTime);
    lastFrameTime = now;
    playTimeMs = advanceLinearTime(playTimeMs, deltaMs, speed, durationMs);
    if (playTimeMs >= durationMs) {
      playTimeMs = durationMs;
      playing = false;
      lastFrameTime = null;
      refresh();
      return;
    }
    refresh();
    rafId = requestAnimationFrame(tick);
  }

  function togglePlayback(): void {
    if (playing) {
      playing = false;
      stopAnimation();
      refresh();
      return;
    }
    if (durationMs <= 0) {
      return;
    }
    if (playTimeMs >= durationMs) {
      playTimeMs = 0;
    }
    playing = true;
    lastFrameTime = null;
    rafId = requestAnimationFrame(tick);
    refresh();
  }

  function stepOrJump(direction: -1 | 1): void {
    if (playing) {
      playTimeMs = jumpTime(playTimeMs, direction, durationMs);
    } else {
      playTimeMs = stepFrame(replay.frames, playTimeMs, direction, durationMs);
    }
    refresh();
  }

  function setSpeed(nextSpeed: number): void {
    speed = nextSpeed;
    syncControls();
  }

  playButton.addEventListener('click', togglePlayback);

  scrubber.addEventListener('input', () => {
    playTimeMs = Math.max(
      0,
      Math.min(durationMs, Number(scrubber.value)),
    );
    lastFrameTime = null;
    refresh();
  });

  speedDownButton.addEventListener('click', () => {
    setSpeed(decreaseSpeed(speed));
  });
  speedUpButton.addEventListener('click', () => {
    setSpeed(increaseSpeed(speed));
  });
  cuesToggle.addEventListener('change', () => {
    showCues = cuesToggle.checked;
    draw();
  });

  window.addEventListener('keydown', (event) => {
    if (event.key === ' ' || event.code === 'Space') {
      if (
        event.target instanceof HTMLInputElement &&
        event.target.type === 'checkbox'
      ) {
        return;
      }
      event.preventDefault();
      togglePlayback();
      return;
    }
    switch (event.key) {
      case 'ArrowLeft':
        event.preventDefault();
        stepOrJump(-1);
        break;
      case 'ArrowRight':
        event.preventDefault();
        stepOrJump(1);
        break;
      case '-':
        event.preventDefault();
        setSpeed(decreaseSpeed(speed));
        break;
      case '+':
      case '=':
        event.preventDefault();
        setSpeed(increaseSpeed(speed));
        break;
    }
  });

  if (typeof ResizeObserver !== 'undefined') {
    const observer = new ResizeObserver(() => {
      measure();
      draw();
    });
    observer.observe(stage);
  }
  window.addEventListener('resize', () => {
    measure();
    draw();
  });

  measure();
  refresh();
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', start);
} else {
  start();
}
