# Design

## Context

`MatchScreen.svelte` drives a 60 FPS `requestAnimationFrame` loop over a `MatchReplay` (`4,801` frames × `22` players for a 4-minute match at 20 Hz). Currently:
- `replay`, `frame`, and `reaction` use Svelte 5 `$state(...)`, creating deep proxies over the entire replay object graph and breaking `WeakMap` identity between raw `result` and proxied `replay`.
- `drawFrame()` unconditionally assigns `canvasEl.width`, `canvasEl.height`, and inline CSS dimensions every frame.
- `renderMatch()` calls `getComputedStyle(document.body)` every frame and redraws the entire static pitch (turf, zones, 68 grid paths, and 132 `fillText` labels) every frame.

## Goals / Non-Goals

**Goals:**
- Eliminate deep Svelte proxy overhead and `WeakMap` cache misses on `MatchReplay` and `SampledFrame`.
- Eliminate per-frame `<canvas>` backing-store reallocation and forced synchronous style recalculation.
- Eliminate per-frame redrawing of static pitch turf, zones, grid, and 132 coordinate labels via an offscreen canvas cache.
- Guard every optimization with deterministic, non-flaky structural unit tests plus an optional manual Vitest benchmark.

**Non-Goals:**
- Changing visual appearance, pitch geometry, or playback behavior.
- Migrating from 2D Canvas to WebGL/PixiJS.
- Changing `MatchReplay` wire format or introducing streaming/binary transport (deferred until longer match durations such as 90 minutes are planned).

## Decisions

### 1. `$state.raw` for immutable playback snapshots in `MatchScreen.svelte`
Replace `$state` with `$state.raw` for:
- `replay = $state.raw<MatchReplay | null>(null)`
- `frame = $state.raw<SampledFrame | null>(null)`
- `reaction = $state.raw<ReactionScene | null>(null)` (when present)

All three are always replaced as whole references rather than mutated in place. Using `$state.raw` preserves exact reference identity (`replay === result`), guarantees `WeakMap` cache hits (`replayMotionCache`, `replayEventIndexCache`, `goalEventsCache`), and reduces `$effect` tracking to single reference reads.

### 2. Guarded canvas buffer sizing in `MatchScreen.svelte`
In `drawFrame()`:
```ts
const targetW = Math.max(0, Math.round(size.width * dpr));
const targetH = Math.max(0, Math.round(size.height * dpr));
const targetCssW = `${size.width}px`;
const targetCssH = `${size.height}px`;
if (canvasEl.width !== targetW || canvasEl.height !== targetH) {
  canvasEl.width = targetW;
  canvasEl.height = targetH;
}
if (canvasEl.style.width !== targetCssW) {
  canvasEl.style.width = targetCssW;
}
if (canvasEl.style.height !== targetCssH) {
  canvasEl.style.height = targetCssH;
}
```
Resetting the transform with `ctx.setTransform(dpr, 0, 0, dpr, 0, 0)` runs every frame without touching `canvasEl.width`/`height` unless the window, pitch geometry, or DPR actually changed.

### 3. Cached `monoFont()` in `renderer2d.ts`
Cache the resolved `--font-mono` value in a module-level variable `cachedMonoFont: string | null = null` (with a small test-only reset helper `resetRendererCache()` if needed for unit tests). Read `getComputedStyle(document.body)` once instead of on every frame.

### 4. Offscreen static pitch cache + batched grid stroke in `renderer2d.ts`
Introduce a lightweight static background cache in `renderer2d.ts`:
- Keyed by: `width`, `height`, `pitchW`, `pitchH`, `padX`, `padY`, `dpr`, `widthCm`, `lengthCm`, and `zones` reference (`replay?.header.zones ?? null`).
- Pass `dpr?: number` in `RenderSceneOptions` (defaulting to `1`) so the offscreen canvas matches the main canvas pixel resolution (`Math.round(size.width * dpr)` × `Math.round(size.height * dpr)` with `offCtx.setTransform(dpr, 0, 0, dpr, 0, 0)`).
- On cache miss: create/reuse an offscreen `HTMLCanvasElement` via `document.createElement('canvas')` (if `document` and `getContext('2d')` are available), draw `drawTurf`, `drawZones`, `drawGrid` (batched into a single `beginPath()` + `stroke()`), and `drawLabels` onto it.
- On cache hit: blit the cached pitch onto the main canvas via `ctx.drawImage(cache.canvas, 0, 0, size.width, size.height)` in a single call, then draw dynamic entities (`drawEntities`).
- Graceful fallback: if `document` is unavailable or `offscreen.getContext('2d')` returns `null` (e.g., minimal unit-test mocks without canvas creation), fall back cleanly to drawing the static layers directly on `ctx`.

### 5. Manual Vitest benchmark (`ynwa-app/src/match/replay.bench.ts`)
Add a Vitest benchmark file exercising `sampleReplayAt` and `advancePlayTime` on a synthetic 240 s (`4,801`-frame, 22-player) `MatchReplay` so developers can measure throughput on demand via `npx vitest bench` without introducing timing flakiness into CI `npm test`.

## Risks / Trade-offs

- **Stale cache if `replay.header.zones` is mutated in place:** `MatchReplay` is treated as immutable after load; keying by `zones` array reference + dimensions invalidates automatically whenever a new replay loads or the viewport resizes.
- **Test mocks for `drawImage`:** Existing mock canvas contexts in `renderer2d.test.ts` and `MatchScreen.test.ts` must support `drawImage` (or test both cached and fallback paths explicitly).

## Test strategy

Every performance invariant is enforced by deterministic, non-flaky structural unit tests (no wall-clock timing assertions in CI):

1. **Deep-proxy / reference identity guard (`ynwa-app/src/components/MatchScreen.test.ts`)**:
   - Spy on `renderMatch` and verify that the `replay` passed to `renderMatch` is referentially identical (`toBe`) to the raw `MatchReplay` resolved by `runMatch` across initial render and subsequent RAF ticks (fails with `$state`, passes with `$state.raw`).
2. **Canvas backing-store reallocation guard (`ynwa-app/src/components/MatchScreen.test.ts`)**:
   - Spy on `canvas.width` and `canvas.height` setters during 10 consecutive RAF ticks at a fixed viewport size; assert each setter is invoked only on initial sizing (and again only after a simulated resize), never on steady-state playback frames.
3. **`getComputedStyle` reflow guard (`ynwa-app/src/match/renderer2d.test.ts`)**:
   - Spy on `window.getComputedStyle` across multiple `renderMatch` calls and assert it is invoked at most once.
4. **Static pitch cache guard (`ynwa-app/src/match/renderer2d.test.ts`)**:
   - Render 2 consecutive frames with identical `size`, `dpr`, and `replay` (different `frame` / `playTimeMs`): assert frame 2 blits via `ctx.drawImage` and calls `ctx.fillText` only for the players (e.g., `N` players, not `132 + N` labels+players).
   - Render a 3rd frame after changing `size` or `replay`: assert the offscreen cache regenerates cleanly.
   - Verify graceful fallback when offscreen `getContext('2d')` returns `null` (static layers still render directly on `ctx`).
5. **Manual benchmark (`ynwa-app/src/match/replay.bench.ts`)**:
   - Benchmarks cold + warm `sampleReplayAt` and `advancePlayTime` over a 4-minute (`4,801`-frame, 22-player) replay via `vitest bench`.

