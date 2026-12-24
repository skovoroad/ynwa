import { describe, expect, it } from 'vitest';
import {
  CENTER_PANE_MIN_WIDTH,
  CODE_AREA_MIN_HEIGHT,
  COLLAPSED_RAIL_WIDTH,
  ERRORS_PANE_DEFAULT_HEIGHT,
  ERRORS_PANE_MAX_HEIGHT,
  ERRORS_PANE_MIN_HEIGHT,
  HORIZONTAL_SPLITTER_HEIGHT,
  LEFT_PANE_MIN_WIDTH,
  RIGHT_PANE_MIN_WIDTH,
  SPLITTER_WIDTH,
  clampErrorsPaneHeight,
  clampLeftPaneWidth,
  clampPaneWidthsForViewport,
  clampRightPaneWidth,
} from './layout';

describe('clampLeftPaneWidth', () => {
  it.each<[string, number, number, number, boolean, number]>([
    ['clamps below minimum up to the minimum', 1600, 100, 280, true, 260],
    ['keeps a desired width within bounds', 1600, 340, 280, true, 340],
    ['clamps above the 54% ratio cap', 1600, 1000, 280, true, 864],
    ['clamps a huge desired width to the ratio cap', 1600, 5000, 280, true, 864],
    ['keeps min/max bounds when right panel is collapsed', 1600, 1000, 280, false, 864],
    ['reserves the expanded right pane and center minimum', 800, 340, 280, true, 250],
    ['uses the collapsed rail instead of the right width', 800, 340, 280, false, 340],
    ['uses rail width when the collapsed right width is stale', 500, 340, 280, false, 201],
  ])(
    '%s',
    (_label, workspaceWidth, leftWidth, rightWidth, rightOpen, expected) => {
      expect(
        clampLeftPaneWidth(workspaceWidth, leftWidth, rightWidth, rightOpen),
      ).toBe(expected);
    },
  );

  it.each<[string, number]>([
    ['zero viewport', 0],
    ['negative viewport', -100],
    ['NaN viewport', Number.NaN],
    ['tiny viewport', 100],
  ])('returns a finite non-negative width for %s', (_label, workspaceWidth) => {
    const result = clampLeftPaneWidth(workspaceWidth, 340, 280, true);

    expect(Number.isFinite(result)).toBe(true);
    expect(result).toBeGreaterThanOrEqual(0);
    if (workspaceWidth === 0 || workspaceWidth < 0 || Number.isNaN(workspaceWidth)) {
      expect(result).toBe(0);
    }
  });

  it('sanitizes non-finite desired widths', () => {
    const result = clampLeftPaneWidth(1600, Number.NaN, 280, true);

    expect(Number.isFinite(result)).toBe(true);
    expect(result).toBeGreaterThanOrEqual(LEFT_PANE_MIN_WIDTH);
  });
});

describe('clampRightPaneWidth', () => {
  it.each<[string, number, number, number, number]>([
    ['clamps below minimum up to the minimum', 1600, 100, 340, 220],
    ['keeps a desired width within bounds', 1600, 300, 340, 300],
    ['clamps above the 44% ratio cap', 1600, 900, 340, 704],
    ['clamps above the center-preserving maximum', 1000, 600, 340, 390],
    ['meets the exact minimum center layout', 750, 280, 260, 220],
    ['shrinks below minimum when the viewport cannot fit it', 500, 300, 0, 220],
    ['has no width when the center minimum consumes the viewport', 100, 300, 0, 0],
  ])(
    '%s',
    (_label, workspaceWidth, rightWidth, leftWidth, expected) => {
      expect(clampRightPaneWidth(workspaceWidth, rightWidth, leftWidth)).toBe(
        expected,
      );
    },
  );

  it.each<[string, number]>([
    ['zero viewport', 0],
    ['negative viewport', -50],
    ['NaN viewport', Number.NaN],
    ['tiny viewport', 20],
  ])('returns a finite non-negative width for %s', (_label, workspaceWidth) => {
    const result = clampRightPaneWidth(workspaceWidth, 280, 340);

    expect(Number.isFinite(result)).toBe(true);
    expect(result).toBeGreaterThanOrEqual(0);
    if (workspaceWidth === 0 || workspaceWidth < 0 || Number.isNaN(workspaceWidth)) {
      expect(result).toBe(0);
    }
  });

  it('sanitizes non-finite desired and neighbor widths', () => {
    const result = clampRightPaneWidth(1600, Number.NaN, Number.NaN);

    expect(Number.isFinite(result)).toBe(true);
    expect(result).toBeGreaterThanOrEqual(RIGHT_PANE_MIN_WIDTH);
  });
});

describe('clampErrorsPaneHeight', () => {
  it('uses the documented default, minimum, and maximum heights', () => {
    expect(ERRORS_PANE_DEFAULT_HEIGHT).toBe(150);
    expect(ERRORS_PANE_MIN_HEIGHT).toBe(90);
    expect(ERRORS_PANE_MAX_HEIGHT).toBe(320);
    expect(CODE_AREA_MIN_HEIGHT).toBe(120);
  });

  it.each<[string, number, number, number]>([
    ['tall center keeps desired height', 900, 150, 150],
    ['tall center clamps to maximum', 900, 1000, 320],
    ['tall center clamps to minimum', 900, 10, 90],
    ['medium center preserves code area minimum', 400, 320, 274],
    ['exact minimum center fits minimum errors height', 216, 200, 90],
    ['short center preserves code area minimum', 250, 150, 124],
    ['very short center clamps below minimum preserving code area', 180, 150, 54],
    ['tiny center returns zero when code area cannot fit', 100, 150, 0],
    ['zero center returns zero', 0, 150, 0],
    ['negative center returns zero', -50, 150, 0],
    ['NaN center returns zero', Number.NaN, 150, 0],
  ])(
    '%s',
    (_label, centerHeight, desiredHeight, expected) => {
      expect(clampErrorsPaneHeight(centerHeight, desiredHeight)).toBe(expected);
    },
  );

  it.each<[string, number, number]>([
    ['tall center', 900, 900],
    ['medium center', 400, 400],
    ['short center', 250, 250],
    ['tiny center', 100, 100],
  ])(
    'never produces NaN or negative heights and preserves the code area on %s',
    (_label, centerHeight, desiredHeight) => {
      const result = clampErrorsPaneHeight(centerHeight, desiredHeight);

      expect(Number.isFinite(result)).toBe(true);
      expect(result).toBeGreaterThanOrEqual(0);
      expect(result).toBeLessThanOrEqual(ERRORS_PANE_MAX_HEIGHT);
      if (centerHeight >= ERRORS_PANE_MIN_HEIGHT + HORIZONTAL_SPLITTER_HEIGHT + CODE_AREA_MIN_HEIGHT) {
        expect(result).toBeGreaterThanOrEqual(ERRORS_PANE_MIN_HEIGHT);
      }
      const codeArea = centerHeight - HORIZONTAL_SPLITTER_HEIGHT - result;
      if (centerHeight >= HORIZONTAL_SPLITTER_HEIGHT + CODE_AREA_MIN_HEIGHT) {
        expect(codeArea).toBeGreaterThanOrEqual(CODE_AREA_MIN_HEIGHT);
      }
    },
  );

  it.each<[string, number, number]>([
    ['NaN desired', 900, Number.NaN],
    ['negative desired', 900, -40],
    ['infinite desired', 900, Number.POSITIVE_INFINITY],
  ])('sanitizes %s into a finite clamped height', (_label, centerHeight, desiredHeight) => {
    const result = clampErrorsPaneHeight(centerHeight, desiredHeight);

    expect(Number.isFinite(result)).toBe(true);
    expect(result).toBeGreaterThanOrEqual(ERRORS_PANE_MIN_HEIGHT);
    expect(result).toBeLessThanOrEqual(ERRORS_PANE_MAX_HEIGHT);
  });
});

describe('clampPaneWidthsForViewport', () => {
  it.each<
    [string, number, number, number, boolean, number, number]
  >([
    ['keeps defaults on a wide expanded viewport', 1600, 340, 280, true, 340, 280],
    ['keeps defaults on a wide collapsed viewport', 1600, 340, 280, false, 340, 280],
    ['clamps both panes on a narrow expanded viewport', 800, 500, 400, true, 260, 270],
    ['fits exact minimum panes at the boundary viewport', 750, 340, 280, true, 260, 220],
    ['frees center space when the right panel is collapsed', 800, 500, 400, false, 432, 352],
    ['shrinks the left pane to keep center usable when ultra-narrow', 500, 340, 280, true, 10, 220],
    ['keeps collapsed left width while keeping center usable', 500, 340, 280, false, 201, 220],
    ['keeps only center and minimal right pane on a tiny viewport', 300, 340, 280, true, 0, 30],
    ['returns zero widths when nothing can fit', 100, 340, 280, true, 0, 0],
  ])(
    '%s',
    (
      _label,
      workspaceWidth,
      leftWidth,
      rightWidth,
      rightOpen,
      expectedLeft,
      expectedRight,
    ) => {
      const result = clampPaneWidthsForViewport(
        workspaceWidth,
        leftWidth,
        rightWidth,
        rightOpen,
      );

      expect(result).toEqual({
        leftWidth: expectedLeft,
        rightWidth: expectedRight,
      });
    },
  );

  it.each<[string, number, number, number, boolean]>([
    ['zero viewport expanded', 0, 0, Number.NaN, true],
    ['negative viewport collapsed', -50, -100, -200, false],
    ['NaN viewport expanded', Number.NaN, 340, 280, true],
    ['tiny viewport collapsed', 20, 340, 280, false],
  ])(
    'returns finite non-negative widths for %s',
    (_label, workspaceWidth, leftWidth, rightWidth, rightOpen) => {
      const result = clampPaneWidthsForViewport(
        workspaceWidth,
        leftWidth,
        rightWidth,
        rightOpen,
      );

      expect(Number.isFinite(result.leftWidth)).toBe(true);
      expect(Number.isFinite(result.rightWidth)).toBe(true);
      expect(result.leftWidth).toBeGreaterThanOrEqual(0);
      expect(result.rightWidth).toBeGreaterThanOrEqual(0);
    },
  );

  it.each<[boolean]>([[true], [false]])(
    'never crushes the center or produces invalid widths across viewport sizes (rightOpen=%s)',
    (rightOpen) => {
      const widths = [0, 100, 270, 300, 500, 749, 750, 800, 1000, 1600, 2400];
      const desired = [
        [100, 100],
        [340, 280],
        [500, 400],
        [5000, 5000],
        [Number.NaN, Number.NaN],
        [-50, -50],
      ] as const;

      for (const workspaceWidth of widths) {
        for (const [leftDesired, rightDesired] of desired) {
          const result = clampPaneWidthsForViewport(
            workspaceWidth,
            leftDesired,
            rightDesired,
            rightOpen,
          );

          expect(Number.isFinite(result.leftWidth)).toBe(true);
          expect(Number.isFinite(result.rightWidth)).toBe(true);
          expect(result.leftWidth).toBeGreaterThanOrEqual(0);
          expect(result.rightWidth).toBeGreaterThanOrEqual(0);
          if (workspaceWidth > 0) {
            expect(result.leftWidth).toBeLessThanOrEqual(workspaceWidth);
            expect(result.rightWidth).toBeLessThanOrEqual(workspaceWidth);
          }
          if (rightOpen) {
            if (workspaceWidth >= 270) {
              const center =
                workspaceWidth -
                result.leftWidth -
                result.rightWidth -
                2 * SPLITTER_WIDTH;
              expect(center).toBeGreaterThanOrEqual(CENTER_PANE_MIN_WIDTH - 1e-6);
            }
            if (workspaceWidth >= 750) {
              expect(result.leftWidth).toBeGreaterThanOrEqual(
                LEFT_PANE_MIN_WIDTH,
              );
              expect(result.rightWidth).toBeGreaterThanOrEqual(
                RIGHT_PANE_MIN_WIDTH,
              );
            }
          } else if (workspaceWidth >= 299) {
            const center =
              workspaceWidth -
              result.leftWidth -
              COLLAPSED_RAIL_WIDTH -
              SPLITTER_WIDTH;
            expect(center).toBeGreaterThanOrEqual(CENTER_PANE_MIN_WIDTH - 1e-6);
          }
        }
      }
    },
  );
});
