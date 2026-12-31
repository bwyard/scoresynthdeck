import { dialsOf, type Slider } from '../dials';
import { KNOBS, PICTURE_BOX } from './measurements';

export type KnobName = {
  readonly name: string;
  readonly width: number;
  readonly dial: Slider | undefined;
};

const middles = KNOBS.map(({ x, width }) => (x + width / 2 - PICTURE_BOX.x) / PICTURE_BOX.width);
const edges = [0, ...middles.slice(1).map((middle, at) => (middle + (middles[at] ?? 0)) / 2), 1];

type Under = { readonly count: number; readonly from: number };

/** The widths are in percent, so that every name is right above its real knob. */
export const knobNames = (
  dials: readonly Slider[],
  { count, from }: Under,
): readonly KnobName[] => {
  const shown = dialsOf(dials, count);
  return KNOBS.map(({ name }, at) => ({
    name,
    width: ((edges[at + 1] ?? 1) - (edges[at] ?? 0)) * 100,
    dial: shown[at - from],
  }));
};

export const lastFree = (knobs: readonly KnobName[]) =>
  knobs.some(({ dial }) => dial) ? knobs.findLast(({ dial }) => !dial)?.name : undefined;
