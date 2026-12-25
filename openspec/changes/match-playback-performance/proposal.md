# Proposal

## Why

Match playback on the desktop app exhibits visible frame drops and startup stutter, especially after match duration doubled to 4 minutes (`4,801` frames). Profiling the code revealed three implementation bugs in the frontend render loop rather than a limitation of 2D canvas:
1. `MatchScreen.svelte` stores `replay` and `frame` in deep Svelte 5 `$state` proxies, wrapping ~105,600 player position objects, causing a `WeakMap` cache miss on `replayMotionCache` on the first RAF frame, and re-subscribing hundreds of reactive signals on every 60 FPS draw.
2. `MatchScreen.svelte` reassigns `canvasEl.width`, `canvasEl.height`, and `canvasEl.style.{width,height}` on every frame (destroying and reallocating the canvas backing buffer 60 times/sec in WebKitGTK) and `renderer2d.ts` calls `getComputedStyle(document.body)` on every frame (triggering forced synchronous style recalculation).
3. `renderer2d.ts` redraws the static pitch background (turf, zones, 68 grid strokes, and 132 `fillText` coordinate labels) from scratch on every frame instead of caching it offscreen.

## What Changes

- Switch `replay`, `frame`, and `reaction` in `ynwa-app/src/components/MatchScreen.svelte` from `$state` to `$state.raw` so `MatchReplay` and per-frame snapshots keep raw object identity and zero deep-proxy overhead.
- Guard `canvasEl.width`, `canvasEl.height`, and `canvasEl.style.{width,height}` updates in `MatchScreen.svelte` so the canvas backing buffer is only resized when target pixel dimensions or DPR actually change.
- Cache the resolved `--font-mono` string in `ynwa-app/src/match/renderer2d.ts` so `getComputedStyle` is not invoked on every animation frame.
- Cache the static pitch layer (turf, zones, batched grid lines, and coordinate labels) onto an offscreen canvas keyed by `(size, dpr, zones/dimensions)` in `renderer2d.ts` (falling back cleanly to direct drawing when offscreen canvas creation is unavailable in minimal test environments), blitting it with a single `drawImage` per frame before drawing players and the ball.
- Add deterministic structural performance regression tests in `MatchScreen.test.ts` and `renderer2d.test.ts` (plus a Vitest benchmark script for manual 4-minute replay profiling) to prevent these bottlenecks from returning.

## Capabilities

### New Capabilities

### Modified Capabilities

*(No spec-level behavior changes: user-visible match layout, visuals, and playback lifecycle remain identical; `skip_specs: true` is set in `.openspec.yaml`.)*

## Impact

- `ynwa-app/src/components/MatchScreen.svelte`, `ynwa-app/src/components/MatchScreen.test.ts`
- `ynwa-app/src/match/renderer2d.ts`, `ynwa-app/src/match/renderer2d.test.ts`
- `ynwa-app/src/match/replay.bench.ts` (manual Vitest benchmark for 4-minute replay sampling/motion throughput)
- No Rust crate, IPC, or spec-contract changes.

