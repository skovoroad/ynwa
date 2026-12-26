import type { MatchReplay } from '../api/types';
import { computePitchSize } from './layout';

export interface RecordedCall {
  op: string;
  args: number[];
  fillStyle: string;
  strokeStyle: string;
  lineWidth: number;
  globalAlpha: number;
  text?: string;
}

export function createMockContext() {
  const calls: RecordedCall[] = [];
  const style = {
    fillStyle: '',
    strokeStyle: '',
    lineWidth: 1,
    globalAlpha: 1,
    font: '',
    textAlign: 'text-align',
    textBaseline: 'alphabetic',
  };
  const record = (op: string, args: number[], text?: string) => {
    calls.push({
      op,
      args,
      fillStyle: String(style.fillStyle),
      strokeStyle: String(style.strokeStyle),
      lineWidth: style.lineWidth,
      globalAlpha: style.globalAlpha,
      text,
    });
  };
  const ctx = {
    get fillStyle() {
      return style.fillStyle;
    },
    set fillStyle(value: string) {
      style.fillStyle = value;
    },
    get strokeStyle() {
      return style.strokeStyle;
    },
    set strokeStyle(value: string) {
      style.strokeStyle = value;
    },
    get lineWidth() {
      return style.lineWidth;
    },
    set lineWidth(value: number) {
      style.lineWidth = value;
    },
    get globalAlpha() {
      return style.globalAlpha;
    },
    set globalAlpha(value: number) {
      style.globalAlpha = value;
    },
    get font() {
      return style.font;
    },
    set font(value: string) {
      style.font = value;
    },
    get textAlign() {
      return style.textAlign;
    },
    set textAlign(value: string) {
      style.textAlign = value;
    },
    get textBaseline() {
      return style.textBaseline;
    },
    set textBaseline(value: string) {
      style.textBaseline = value;
    },
    fillRect: (...args: number[]) => record('fillRect', args),
    strokeRect: (...args: number[]) => record('strokeRect', args),
    beginPath: () => record('beginPath', []),
    closePath: () => record('closePath', []),
    setLineDash: (segments: number[]) => record('setLineDash', segments),
    moveTo: (...args: number[]) => record('moveTo', args),
    lineTo: (...args: number[]) => record('lineTo', args),
    arc: (...args: number[]) => record('arc', args),
    ellipse: (...args: number[]) => record('ellipse', args),
    fill: () => record('fill', []),
    stroke: () => record('stroke', []),
    setTransform: (...args: number[]) => record('setTransform', args),
    drawImage: (_source: unknown, ...args: number[]) =>
      record('drawImage', args),
    fillText: (text: string, x: number, y: number) =>
      record('fillText', [x, y], text),
    strokeText: (text: string, x: number, y: number) =>
      record('strokeText', [x, y], text),
    save: () => record('save', []),
    restore: () => record('restore', []),
  };
  return {
    ctx: ctx as unknown as CanvasRenderingContext2D,
    calls,
    style,
  };
}

export const BASE_SIZE = computePitchSize(800, 500, 6800, 10500);

export function headerWith(
  overrides: Partial<MatchReplay['header']> = {},
): MatchReplay['header'] {
  return {
    width_cm: 1000,
    length_cm: 2000,
    sample_rate_hz: 20,
    duration_ms: 1000,
    teams: [
      { team_id: 'home', display_name: 'Home' },
      { team_id: 'away', display_name: 'Away' },
    ],
    players: [
      { team_index: 0, number: 7, name: 'Home 7' },
      { team_index: 1, number: 9, name: 'Away 9' },
    ],
    zones: [],
    ...overrides,
  };
}

export function replayWith(
  headerOverrides: Partial<MatchReplay['header']> = {},
): MatchReplay {
  return {
    header: headerWith(headerOverrides),
    frames: [],
    events: [],
  };
}

export function project(
  x_cm: number,
  z_cm: number,
  size = BASE_SIZE,
  header = headerWith(),
) {
  return {
    x: size.padX + (z_cm / header.length_cm) * size.pitchW,
    y: size.padY + (x_cm / header.width_cm) * size.pitchH,
  };
}

export function callsMatching(
  calls: RecordedCall[],
  predicate: (call: RecordedCall) => boolean,
) {
  return calls.filter(predicate);
}
