import { TICKS_IN_BAR } from './song';
import type { Sweep } from './types/Sweep';
import type { SweepPoint } from './types/SweepPoint';

type Way = { readonly from: number; readonly to: number; readonly over: number };
/** From here to there in the last bars of all. The engine makes the same. */
export const straightMove = ({ from, to, over }: Way, bars: number): SweepPoint[] => [
  { at: (bars - over) * TICKS_IN_BAR, value: from },
  { at: bars * TICKS_IN_BAR, value: to },
];

const HEIGHT = 100;
/** The line of a move in a picture of 100 by 100. Before its first point and after its last one it is level. */
export const slopeOf = ({ points, ticks }: Pick<Sweep, 'points' | 'ticks'>) => {
  const [first, last] = [points[0], points.at(-1)];
  if (!first || !last) return '';
  return [{ ...first, at: 0 }, ...points, { ...last, at: ticks }]
    .map(({ at, value }) => `${String((at / ticks) * HEIGHT)},${String((1 - value) * HEIGHT)}`)
    .join(' ');
};
