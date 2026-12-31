<script lang="ts">
  import { onMount } from 'svelte';
  import type { TeamDetails } from '../api/types';
  import { messages } from '../i18n';
  import {
    PITCH_MODES,
    assignSetPieceTaker,
    findSetPieceTaker,
    movePlayerPosition,
    type GridCell,
    type PitchMode,
    type PitchModeId,
    type PositionSource,
  } from '../editor/pitchModel';
  import {
    computePitchMetrics,
    drawTacticalPitch,
    hitTestPitchMarker,
    pxToCell,
    type PitchMetrics,
  } from '../editor/pitchRenderer';

  interface Props {
    team: TeamDetails;
    selectedPlayerNumber: number;
    onSelectPlayer: (playerNumber: number) => void;
    onPositionsPreview: (team: TeamDetails) => void;
    onPositionsCommit: (team: TeamDetails) => void;
  }

  let {
    team,
    selectedPlayerNumber,
    onSelectPlayer,
    onPositionsPreview,
    onPositionsCommit,
  }: Props = $props();

  let activeModeId = $state<PitchModeId>('play_attack');
  let hoverCell = $state<GridCell | null>(null);
  let metrics = $state<PitchMetrics | null>(null);
  let canvasEl = $state<HTMLCanvasElement | undefined>(undefined);
  let wrapEl = $state<HTMLElement | undefined>(undefined);
  let resizeObserver: ResizeObserver | null = null;
  let dragTarget: {
    playerNumber: number;
    field: string;
    source: PositionSource;
    initialValue: string;
    latestTeam: TeamDetails;
  } | null = null;

  let activeMode = $derived<PitchMode>(
    PITCH_MODES.find((mode) => mode.id === activeModeId) ?? PITCH_MODES[0],
  );
  let playModes = $derived(PITCH_MODES.filter((mode) => mode.group === 'play'));
  let setPieceModes = $derived(
    PITCH_MODES.filter((mode) => mode.group === 'setpiece'),
  );
  let takerNumber = $derived<number | null>(
    activeMode.kind === 'set_piece' && activeMode.requiresOnBall
      ? findSetPieceTaker(team, activeMode.key)
      : null,
  );
  let assignDisabled = $derived(
    takerNumber === null || selectedPlayerNumber === takerNumber,
  );
  let modeLabels = $derived(messages.editor.pitch.modes);

  function selectMode(modeId: PitchModeId) {
    activeModeId = modeId;
    hoverCell = null;
    dragTarget = null;
  }

  function measure() {
    if (!wrapEl) {
      return;
    }
    const rect = wrapEl.getBoundingClientRect();
    const availW = wrapEl.clientWidth || rect.width;
    const availH = wrapEl.clientHeight || rect.height;
    const dpr = window.devicePixelRatio || 1;
    const next = computePitchMetrics(availW, availH, dpr);
    metrics = next;
    if (!canvasEl) {
      return;
    }
    if (!next) {
      canvasEl.width = 0;
      canvasEl.height = 0;
      return;
    }
    canvasEl.width = Math.round(next.width * dpr);
    canvasEl.height = Math.round(next.height * dpr);
    canvasEl.style.width = `${next.width}px`;
    canvasEl.style.height = `${next.height}px`;
    draw();
  }

  function draw() {
    if (!metrics || !canvasEl) {
      return;
    }
    const ctx = canvasEl.getContext('2d');
    if (!ctx) {
      return;
    }
    ctx.setTransform(metrics.dpr, 0, 0, metrics.dpr, 0, 0);
    drawTacticalPitch(ctx, metrics, {
      team,
      mode: activeMode,
      selectedPlayerNumber,
      hoverCell,
    });
  }

  $effect(() => {
    void team;
    void activeMode;
    void selectedPlayerNumber;
    void hoverCell;
    void metrics;
    void canvasEl;
    draw();
  });

  function canvasPoint(event: PointerEvent): { x: number; y: number } | null {
    if (!canvasEl) {
      return null;
    }
    const rect = canvasEl.getBoundingClientRect();
    return { x: event.clientX - rect.left, y: event.clientY - rect.top };
  }

  function capturePointer(pointerId: number) {
    if (canvasEl && typeof canvasEl.setPointerCapture === 'function') {
      try {
        canvasEl.setPointerCapture(pointerId);
      } catch {
        // Pointer capture is best-effort in non-browser test environments.
      }
    }
  }

  function releasePointer(pointerId: number) {
    if (canvasEl && typeof canvasEl.releasePointerCapture === 'function') {
      try {
        canvasEl.releasePointerCapture(pointerId);
      } catch {
        // Pointer capture is best-effort in non-browser test environments.
      }
    }
  }

  function handlePointerDown(event: PointerEvent) {
    if (!metrics) {
      return;
    }
    const point = canvasPoint(event);
    if (!point) {
      return;
    }
    const hit = hitTestPitchMarker(
      metrics,
      team,
      activeMode,
      selectedPlayerNumber,
      point.x,
      point.y,
    );
    if (!hit) {
      return;
    }
    hoverCell = pxToCell(metrics, point.x, point.y);
    dragTarget = {
      playerNumber: hit.playerNumber,
      field: hit.field,
      source: activeMode.kind === 'pair' ? 'play' : 'set_piece',
      initialValue: positionValue(
        team,
        hit.playerNumber,
        activeMode.kind === 'pair' ? 'play' : 'set_piece',
        hit.field,
      ),
      latestTeam: team,
    };
    onSelectPlayer(hit.playerNumber);
    capturePointer(event.pointerId);
  }

  function positionValue(
    targetTeam: TeamDetails,
    playerNumber: number,
    source: PositionSource,
    field: string,
  ): string {
    const player = targetTeam.players.find(
      (candidate) => candidate.number === playerNumber,
    );
    if (!player) {
      return '';
    }
    return source === 'play'
      ? (player.play_positions[field] ?? '')
      : (player.set_piece_positions[field] ?? '');
  }

  function handlePointerMove(event: PointerEvent) {
    if (!metrics) {
      return;
    }
    const point = canvasPoint(event);
    if (!point) {
      return;
    }
    const cell = pxToCell(metrics, point.x, point.y);
    hoverCell = cell;
    if (!dragTarget) {
      return;
    }
    const updated = movePlayerPosition(
      dragTarget.latestTeam,
      dragTarget.playerNumber,
      dragTarget.source,
      dragTarget.field,
      cell,
    );
    if (updated !== dragTarget.latestTeam) {
      dragTarget.latestTeam = updated;
      onPositionsPreview(updated);
    }
  }

  function handlePointerEnd(event: PointerEvent) {
    const target = dragTarget;
    if (target) {
      releasePointer(event.pointerId);
      const finalValue = positionValue(
        target.latestTeam,
        target.playerNumber,
        target.source,
        target.field,
      );
      if (finalValue !== target.initialValue) {
        onPositionsCommit(target.latestTeam);
      }
    }
    dragTarget = null;
  }

  function handlePointerLeave() {
    if (!dragTarget) {
      hoverCell = null;
    }
  }

  function handleTakerBadgeClick() {
    if (takerNumber !== null) {
      onSelectPlayer(takerNumber);
    }
  }

  function handleAssignTaker() {
    if (
      activeMode.kind !== 'set_piece' ||
      !activeMode.requiresOnBall ||
      takerNumber === null ||
      selectedPlayerNumber === takerNumber
    ) {
      return;
    }
    const updated = assignSetPieceTaker(
      team,
      activeMode.key,
      selectedPlayerNumber,
    );
    if (updated !== team) {
      onPositionsCommit(updated);
    }
  }

  onMount(() => {
    measure();
    if (typeof ResizeObserver !== 'undefined' && wrapEl) {
      resizeObserver = new ResizeObserver(measure);
      resizeObserver.observe(wrapEl);
    }
    window.addEventListener('resize', measure);
    return () => {
      resizeObserver?.disconnect();
      window.removeEventListener('resize', measure);
    };
  });
</script>

<div
  class="tactical-pitch-pane"
  data-testid="tactical-pitch-pane"
  data-pitch-mode={activeMode.id}
  data-selected-player={selectedPlayerNumber}
  data-taker-player={takerNumber ?? ''}
>
  <div
    class="pitch-mode-bar"
    role="group"
    aria-label={messages.editor.pitch.modeBarLabel}
    data-testid="pitch-mode-bar"
  >
    <div
      class="pitch-mode-group"
      role="group"
      aria-label={messages.editor.pitch.groupPlay}
      data-testid="pitch-mode-group-play"
    >
      {#each playModes as mode (mode.id)}
        <button
          type="button"
          class={`pitch-mode-btn${mode.id === activeModeId ? ' active' : ''}`}
          data-testid={`pitch-mode-${mode.id}`}
          aria-pressed={mode.id === activeModeId}
          onclick={() => selectMode(mode.id)}
        >
          {modeLabels[mode.id]}
        </button>
      {/each}
    </div>
    <div
      class="pitch-mode-group"
      role="group"
      aria-label={messages.editor.pitch.groupSetPiece}
      data-testid="pitch-mode-group-setpiece"
    >
      {#each setPieceModes as mode (mode.id)}
        <button
          type="button"
          class={`pitch-mode-btn${mode.id === activeModeId ? ' active' : ''}`}
          data-testid={`pitch-mode-${mode.id}`}
          aria-pressed={mode.id === activeModeId}
          onclick={() => selectMode(mode.id)}
        >
          {modeLabels[mode.id]}
        </button>
      {/each}
    </div>
  </div>

  <div class="pitch-canvas-wrap" data-testid="pitch-canvas-wrap" bind:this={wrapEl}>
    <canvas
      class="tactical-pitch-canvas"
      data-testid="tactical-pitch-canvas"
      data-pitch-mode={activeMode.id}
      data-selected-player={selectedPlayerNumber}
      data-taker-player={takerNumber ?? ''}
      data-pitch-cell={metrics?.cell ?? ''}
      data-pad-left={metrics?.padL ?? ''}
      data-pad-top={metrics?.padT ?? ''}
      bind:this={canvasEl}
      onpointerdown={handlePointerDown}
      onpointermove={handlePointerMove}
      onpointerup={handlePointerEnd}
      onpointercancel={handlePointerEnd}
      onpointerleave={handlePointerLeave}
    ></canvas>
  </div>

  <div class="pitch-bottom-bar" data-testid="pitch-bottom-bar">
    {#if activeMode.kind === 'pair'}
      <div class="pitch-legend" data-testid="pitch-legend">
        <span class="pitch-legend-item">
          <span class="pitch-legend-dot legend-base" aria-hidden="true"></span>
          {messages.editor.pitch.legendBase}
        </span>
        <span class="pitch-legend-item">
          <span
            class={`pitch-legend-dot ${activeMode.tone === 'attack' ? 'legend-attack' : 'legend-defense'}`}
            aria-hidden="true"
          ></span>
          {activeMode.tone === 'attack'
            ? messages.editor.pitch.legendAttack
            : messages.editor.pitch.legendDefence}
        </span>
      </div>
    {:else if activeMode.requiresOnBall}
      <div class="pitch-taker-slot" data-testid="pitch-taker-slot">
        <span class="pitch-taker-label">
          {messages.editor.pitch.takerLabel}
        </span>
        <button
          type="button"
          class={`pitch-taker-badge${selectedPlayerNumber === takerNumber ? ' selected' : ''}`}
          data-testid="pitch-taker-badge"
          data-taker-player={takerNumber ?? ''}
          aria-pressed={selectedPlayerNumber === takerNumber}
          disabled={takerNumber === null}
          onclick={handleTakerBadgeClick}
        >
          {messages.editor.pitch.takerBadge(takerNumber ?? 0)}
        </button>
        <button
          type="button"
          class="btn-ide-primary pitch-assign-taker-btn"
          data-testid="pitch-assign-taker-btn"
          disabled={assignDisabled}
          onclick={handleAssignTaker}
        >
          {messages.editor.pitch.assignTaker(selectedPlayerNumber)}
        </button>
      </div>
    {:else}
      <div class="pitch-opp-caption" data-testid="pitch-opp-caption">
        {messages.editor.pitch.oppSetPieceCaption}
      </div>
    {/if}
  </div>
</div>
