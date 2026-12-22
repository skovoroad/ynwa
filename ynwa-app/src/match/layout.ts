const BASE_PAD_X = 24;
const BASE_PAD_Y = 18;

export interface PitchSize {
  width: number;
  height: number;
  padX: number;
  padY: number;
  pitchW: number;
  pitchH: number;
}

const EMPTY: PitchSize = {
  width: 0,
  height: 0,
  padX: 0,
  padY: 0,
  pitchW: 0,
  pitchH: 0,
};

export function computePitchSize(
  availW: number,
  availH: number,
  fieldWidthCm: number,
  fieldLengthCm: number,
): PitchSize {
  if (!(availW > 0) || !(availH > 0)) {
    return { ...EMPTY };
  }

  const aspect =
    fieldWidthCm > 0 && fieldLengthCm > 0
      ? fieldLengthCm / fieldWidthCm
      : 40 / 26;
  // Keep enough horizontal padding for the goal net depth on large viewports.
  const padX = Math.min(
    Math.max(BASE_PAD_X, availH * 0.05),
    availW / 4,
    availH / 4,
  );
  const padY = Math.min(BASE_PAD_Y, availH / 4);

  const fullHeightWidth = (availH - 2 * padY) * aspect + 2 * padX;
  const useFullHeight = fullHeightWidth <= availW;
  const width = useFullHeight ? fullHeightWidth : availW;
  const height = useFullHeight
    ? availH
    : (availW - 2 * padX) / aspect + 2 * padY;

  return {
    width,
    height,
    padX,
    padY,
    pitchW: Math.max(0, width - 2 * padX),
    pitchH: Math.max(0, height - 2 * padY),
  };
}
