<script lang="ts">
  import { onMount } from 'svelte';
  import { runMatch } from '../api/simulation';
  import {
    isApiError,
    type ApiErrorCode,
    type MatchReplay,
    type TeamSummary,
  } from '../api/types';
  import { messages } from '../i18n';
  import { computePitchSize } from '../match/layout';
  import {
    formatClock,
    sampleReplayAt,
    scoreAt,
    type SampledFrame,
  } from '../match/replay';
  import { renderMatch } from '../match/renderer2d';
  import MatchErrorModal from './MatchErrorModal.svelte';
  import ExitMatchModal from './ExitMatchModal.svelte';

  interface Props {
    homeTeam: TeamSummary;
    awayTeam: TeamSummary;
    onexit?: () => void;
  }

  let { homeTeam, awayTeam, onexit }: Props = $props();

  let loadState = $state<'loading' | 'ready' | 'error'>('loading');
  let playbackState = $state<'paused' | 'playing' | 'finished'>('paused');
  let replay = $state<MatchReplay | null>(null);
  let frame = $state<SampledFrame | null>(null);
  let playTimeMs = $state(0);
  let errorModalOpen = $state(false);
  let errorMessage = $state('');
  let exitConfirmOpen = $state(false);
  let mainWidth = $state(0);
  let mainHeight = $state(0);
  let mainEl = $state<HTMLElement | undefined>(undefined);
  let canvasEl = $state<HTMLCanvasElement | undefined>(undefined);

  let requestCounter = 0;
  let rafId: number | null = null;
  let lastFrameTime: number | null = null;
  let resizeObserver: ResizeObserver | null = null;

  const knownErrorMessages: Record<ApiErrorCode, string> = {
    SIMULATION_ERROR: messages.match.errors.SIMULATION_ERROR,
    STORAGE_ERROR: messages.match.errors.STORAGE_ERROR,
    NOT_IMPLEMENTED: messages.match.errors.NOT_IMPLEMENTED,
  };

  function errorMessageFor(error: unknown): string {
    if (isApiError(error) && error.code in knownErrorMessages) {
      return knownErrorMessages[error.code as ApiErrorCode];
    }
    return messages.match.errors.unknown;
  }

  let score = $derived(
    replay ? scoreAt(replay, playTimeMs) : ([0, 0] as [number, number]),
  );
  let pitchSize = $derived(
    computePitchSize(
      mainWidth,
      mainHeight,
      replay?.header.width_cm ?? 6800,
      replay?.header.length_cm ?? 10500,
    ),
  );
  let durationMs = $derived(replay?.header.duration_ms ?? 0);
  let progressPercent = $derived(
    durationMs > 0 ? Math.min(100, (playTimeMs / durationMs) * 100) : 0,
  );
  let playButtonDisabled = $derived(loadState === 'loading');
  let playButtonLabel = $derived.by(() => {
    if (loadState === 'loading') {
      return messages.match.preparing;
    }
    if (loadState === 'error') {
      return messages.match.start;
    }
    if (playbackState === 'playing') {
      return messages.match.pause;
    }
    if (playbackState === 'finished') {
      return messages.match.replay;
    }
    return playTimeMs > 0 ? messages.match.resume : messages.match.start;
  });

  function measure() {
    if (!mainEl) {
      return;
    }
    const rect = mainEl.getBoundingClientRect();
    mainWidth = mainEl.clientWidth || rect.width || window.innerWidth;
    mainHeight =
      mainEl.clientHeight ||
      rect.height ||
      Math.max(0, window.innerHeight - 46 - 52);
  }

  function drawFrame() {
    if (!canvasEl) {
      return;
    }
    const size = pitchSize;
    const ctx = canvasEl.getContext('2d');
    const dpr = window.devicePixelRatio || 1;
    canvasEl.width = Math.max(0, Math.round(size.width * dpr));
    canvasEl.height = Math.max(0, Math.round(size.height * dpr));
    canvasEl.style.width = `${size.width}px`;
    canvasEl.style.height = `${size.height}px`;
    if (!ctx) {
      return;
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    renderMatch(ctx, { replay, frame, size, playTimeMs });
  }

  $effect(() => {
    // Track all inputs that require a redraw.
    void pitchSize;
    void replay;
    void frame;
    void playTimeMs;
    void canvasEl;
    drawFrame();
  });

  function stopRaf() {
    if (rafId !== null) {
      cancelAnimationFrame(rafId);
      rafId = null;
    }
  }

  function stepPlayback(now: number) {
    rafId = null;
    if (playbackState !== 'playing' || !replay) {
      return;
    }
    if (lastFrameTime === null) {
      lastFrameTime = now;
    }
    const delta = Math.max(0, now - lastFrameTime);
    lastFrameTime = now;
    const duration = replay.header.duration_ms;
    const nextTime = Math.min(duration, playTimeMs + delta);
    playTimeMs = nextTime;
    frame = sampleReplayAt(replay, nextTime);
    if (nextTime >= duration) {
      playbackState = 'finished';
      return;
    }
    rafId = requestAnimationFrame(stepPlayback);
  }

  function beginPlaying() {
    if (!replay) {
      return;
    }
    stopRaf();
    playbackState = 'playing';
    lastFrameTime = null;
    rafId = requestAnimationFrame(stepPlayback);
  }

  function loadSimulation() {
    const requestId = ++requestCounter;
    stopRaf();
    lastFrameTime = null;
    loadState = 'loading';
    playbackState = 'paused';
    replay = null;
    frame = null;
    playTimeMs = 0;
    errorModalOpen = false;
    errorMessage = '';

    runMatch(homeTeam.team_id, awayTeam.team_id)
      .then((result) => {
        if (requestId !== requestCounter) {
          return;
        }
        replay = result;
        playTimeMs = 0;
        frame = sampleReplayAt(result, 0);
        playbackState = 'paused';
        loadState = 'ready';
      })
      .catch((error) => {
        if (requestId !== requestCounter) {
          return;
        }
        loadState = 'error';
        playbackState = 'paused';
        errorMessage = errorMessageFor(error);
        errorModalOpen = true;
      });
  }

  function handlePrimary() {
    if (loadState === 'loading') {
      return;
    }
    if (loadState === 'error') {
      loadSimulation();
      return;
    }
    if (!replay) {
      return;
    }
    if (playbackState === 'playing') {
      playbackState = 'paused';
      lastFrameTime = null;
      stopRaf();
      return;
    }
    if (playbackState === 'finished') {
      playTimeMs = 0;
      frame = sampleReplayAt(replay, 0);
      beginPlaying();
      return;
    }
    beginPlaying();
  }

  function dismissError() {
    errorModalOpen = false;
  }

  function openExit() {
    exitConfirmOpen = true;
  }

  function cancelExit() {
    exitConfirmOpen = false;
  }

  function confirmExit() {
    exitConfirmOpen = false;
    requestCounter += 1;
    stopRaf();
    lastFrameTime = null;
    onexit?.();
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      if (exitConfirmOpen) {
        event.preventDefault();
        cancelExit();
        return;
      }
      if (errorModalOpen) {
        event.preventDefault();
        dismissError();
      }
      return;
    }
    if (event.code === 'Space' || event.key === ' ') {
      if (loadState !== 'ready' || errorModalOpen || exitConfirmOpen) {
        return;
      }
      event.preventDefault();
      handlePrimary();
    }
  }

  onMount(() => {
    measure();
    if (typeof ResizeObserver !== 'undefined' && mainEl) {
      resizeObserver = new ResizeObserver(measure);
      resizeObserver.observe(mainEl);
    }
    window.addEventListener('resize', measure);
    loadSimulation();

    return () => {
      requestCounter += 1;
      stopRaf();
      resizeObserver?.disconnect();
      window.removeEventListener('resize', measure);
    };
  });
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="match-screen" data-testid="match-screen">
  <header class="match-toolbar" data-testid="match-toolbar">
    <div class="toolbar-group toolbar-group-left" data-testid="match-toolbar-left">
      <div class="tv-scoreboard" data-testid="match-scoreboard">
        <span class="scoreboard-kit kit-home" aria-hidden="true"></span>
        <span class="scoreboard-team" data-testid="match-home-name">
          {homeTeam.display_name}
        </span>
        <span class="scoreboard-score" data-testid="match-score">
          {score[0]} : {score[1]}
        </span>
        <span class="scoreboard-team" data-testid="match-away-name">
          {awayTeam.display_name}
        </span>
        <span class="scoreboard-kit kit-away" aria-hidden="true"></span>
        <span class="scoreboard-clock" data-testid="match-clock">
          {formatClock(playTimeMs)}
        </span>
      </div>
      {#if playbackState === 'finished'}
        <span class="fulltime-badge" data-testid="match-fulltime-badge">
          {messages.match.fullTime}
        </span>
      {/if}
    </div>
    <div class="toolbar-group toolbar-group-right" data-testid="match-toolbar-right">
      <button
        class="btn-ghost btn-ucl-back match-exit-btn"
        data-testid="match-exit-btn"
        onclick={openExit}
      >
        {messages.match.exit}
      </button>
    </div>
  </header>

  <main class="match-main" data-testid="match-main" bind:this={mainEl}>
    <div class="match-stage" data-testid="match-stage">
      <canvas
        class="match-pitch-canvas"
        data-testid="match-pitch-canvas"
        bind:this={canvasEl}
      ></canvas>
    </div>
    <aside class="match-sidebar" data-testid="match-sidebar"></aside>
  </main>

  <footer class="match-controls" data-testid="match-controls">
    <button
      class="btn-ucl-primary match-play-btn"
      data-testid="match-play-btn"
      disabled={playButtonDisabled}
      onclick={handlePrimary}
    >
      {playButtonLabel}
    </button>
    <div
      class="match-progress"
      data-testid="match-progress"
      role="progressbar"
      aria-valuemin="0"
      aria-valuemax={durationMs}
      aria-valuenow={Math.round(playTimeMs)}
    >
      <div
        class="match-progress-fill"
        data-testid="match-progress-fill"
        style={`width: ${progressPercent}%`}
      ></div>
    </div>
  </footer>

  <MatchErrorModal
    open={errorModalOpen}
    message={errorMessage}
    onclose={dismissError}
  />
  <ExitMatchModal
    open={exitConfirmOpen}
    finished={playbackState === 'finished'}
    onconfirm={confirmExit}
    oncancel={cancelExit}
  />
</div>
