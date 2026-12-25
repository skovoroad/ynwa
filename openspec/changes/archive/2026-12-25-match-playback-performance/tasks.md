# Tasks

## 1. MatchScreen: `$state.raw` and guarded canvas buffer sizing

- [x] 1.1 Red: Add structural tests in `ynwa-app/src/components/MatchScreen.test.ts` asserting that (a) `renderMatch` receives the exact raw `MatchReplay` reference (`toBe`) without Svelte proxy wrapping, and (b) `canvas.width` / `canvas.height` setters are not re-invoked across steady-state RAF playback frames (only on initial mount and actual viewport resize); confirm `npm --prefix ynwa-app test` fails.
- [x] 1.2 Green: Switch `replay`, `frame`, and `reaction` to `$state.raw` and guard `canvasEl.width`, `canvasEl.height`, and `canvasEl.style.{width,height}` updates in `ynwa-app/src/components/MatchScreen.svelte`; verify `npm --prefix ynwa-app test` passes for `MatchScreen.test.ts`.

## 2. Renderer2D: cached `monoFont`, batched grid, and offscreen static pitch cache

- [x] 2.1 Red: Add structural tests in `ynwa-app/src/match/renderer2d.test.ts` asserting that (a) `window.getComputedStyle` is called at most once across repeated `renderMatch` calls, (b) consecutive frames with unchanged `size`, `dpr`, and `replay` blit the static pitch via `ctx.drawImage` and invoke `ctx.fillText` only for player numbers (not the 132 static grid labels), (c) changing `size`, `dpr`, or `replay` invalidates and rebuilds the offscreen cache, and (d) when offscreen canvas `getContext('2d')` is unavailable, static layers still draw directly on `ctx`; confirm `npm --prefix ynwa-app test` fails.
- [x] 2.2 Green: Cache `monoFont()`, batch `drawGrid` into a single path stroke, add the offscreen static pitch cache keyed by `(size, dpr, widthCm, lengthCm, zones)` with graceful fallback in `ynwa-app/src/match/renderer2d.ts`, and pass `dpr` from `MatchScreen.svelte`; verify `npm --prefix ynwa-app test` passes for `renderer2d.test.ts` and `MatchScreen.test.ts`.

## 3. Manual Vitest benchmark and full verification

- [x] 3.1 Add `ynwa-app/src/match/replay.bench.ts` benchmarking `sampleReplayAt` (cold and warm cache) and `advancePlayTime` on a synthetic 240 s (`4,801`-frame, 22-player) `MatchReplay`, and verify `npx --prefix ynwa-app vitest bench --run` executes cleanly.
- [x] 3.2 Run full verification suite: `npm --prefix ynwa-app run check`, `npm --prefix ynwa-app test`, and `npm --prefix ynwa-app run test:e2e`.

