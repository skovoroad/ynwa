export const LEFT_PANE_DEFAULT_WIDTH = 340;
export const RIGHT_PANE_DEFAULT_WIDTH = 280;
export const LEFT_PANE_MIN_WIDTH = 260;
export const RIGHT_PANE_MIN_WIDTH = 220;
export const CENTER_PANE_MIN_WIDTH = 260;
export const LEFT_PANE_MAX_RATIO = 0.54;
export const RIGHT_PANE_MAX_RATIO = 0.44;
export const SPLITTER_WIDTH = 5;
export const COLLAPSED_RAIL_WIDTH = 34;

export interface PaneWidths {
  leftWidth: number;
  rightWidth: number;
}

function sanitizeWorkspaceWidth(width: number): number {
  return Number.isFinite(width) && width > 0 ? width : 0;
}

function sanitizeNonNegative(value: number): number {
  return Number.isFinite(value) ? Math.max(0, value) : 0;
}

function clamp(value: number, lower: number, upper: number): number {
  return Math.max(lower, Math.min(upper, value));
}

export function clampLeftPaneWidth(
  workspaceWidth: number,
  leftWidth: number,
  rightWidth: number,
  rightOpen = true,
): number {
  const workspace = sanitizeWorkspaceWidth(workspaceWidth);
  if (workspace === 0) {
    return 0;
  }
  const right = sanitizeNonNegative(rightWidth);
  const occupiedAfterLeft =
    SPLITTER_WIDTH +
    (rightOpen ? SPLITTER_WIDTH + right : COLLAPSED_RAIL_WIDTH);
  const maxByCenter = workspace - occupiedAfterLeft - CENTER_PANE_MIN_WIDTH;
  const upper = Math.max(
    0,
    Math.min(workspace * LEFT_PANE_MAX_RATIO, maxByCenter),
  );
  const lower = Math.min(LEFT_PANE_MIN_WIDTH, upper);
  return clamp(sanitizeNonNegative(leftWidth), lower, upper);
}

export function clampRightPaneWidth(
  workspaceWidth: number,
  rightWidth: number,
  leftWidth: number,
): number {
  const workspace = sanitizeWorkspaceWidth(workspaceWidth);
  if (workspace === 0) {
    return 0;
  }
  const left = sanitizeNonNegative(leftWidth);
  const maxByCenter =
    workspace - left - 2 * SPLITTER_WIDTH - CENTER_PANE_MIN_WIDTH;
  const upper = Math.max(
    0,
    Math.min(workspace * RIGHT_PANE_MAX_RATIO, maxByCenter),
  );
  const lower = Math.min(RIGHT_PANE_MIN_WIDTH, upper);
  return clamp(sanitizeNonNegative(rightWidth), lower, upper);
}

export function clampPaneWidthsForViewport(
  workspaceWidth: number,
  leftWidth: number,
  rightWidth: number,
  rightOpen: boolean,
): PaneWidths {
  const workspace = sanitizeWorkspaceWidth(workspaceWidth);
  if (workspace === 0) {
    return { leftWidth: 0, rightWidth: 0 };
  }

  const desiredLeft = sanitizeNonNegative(leftWidth);
  const desiredRight = sanitizeNonNegative(rightWidth);

  if (!rightOpen) {
    const right = clampRightPaneWidth(workspace, desiredRight, 0);
    const left = clampLeftPaneWidth(workspace, desiredLeft, right, false);
    return { leftWidth: left, rightWidth: right };
  }

  const minTotal =
    LEFT_PANE_MIN_WIDTH +
    RIGHT_PANE_MIN_WIDTH +
    2 * SPLITTER_WIDTH +
    CENTER_PANE_MIN_WIDTH;
  if (workspace >= minTotal) {
    const rightUpperWithMinLeft = Math.max(
      0,
      Math.min(
        workspace * RIGHT_PANE_MAX_RATIO,
        workspace -
          LEFT_PANE_MIN_WIDTH -
          2 * SPLITTER_WIDTH -
          CENTER_PANE_MIN_WIDTH,
      ),
    );
    let right = clamp(
      desiredRight,
      Math.min(RIGHT_PANE_MIN_WIDTH, rightUpperWithMinLeft),
      rightUpperWithMinLeft,
    );
    const left = clampLeftPaneWidth(workspace, desiredLeft, right, true);
    right = clampRightPaneWidth(workspace, right, left);
    return { leftWidth: left, rightWidth: right };
  }

  const right = clampRightPaneWidth(workspace, desiredRight, 0);
  const left = clampLeftPaneWidth(workspace, desiredLeft, right, true);
  return { leftWidth: left, rightWidth: right };
}
