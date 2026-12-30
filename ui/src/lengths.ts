import type { Grid } from './types/Grid';
import type { NoteLength } from './types/NoteLength';

/** What a length is called, in ticks. */
const NAMES: Readonly<Record<number, string>> = {
  1920: 'Half',
  960: 'Quarter',
  480: 'Eighth',
  240: '16th',
  120: '32nd',
  60: '64th',
};
export const TRIPLET = 'Triplet';
/** A beat, in ticks. */
export const BEAT = 960;

/** Such as "16th", "16th Triplet" or "Dotted Eighth". These words are the same everywhere. */
export const lengthName = (ticks: number) => {
  const threeInTwo = NAMES[(ticks * 3) / 2];
  const withHalf = NAMES[(ticks * 2) / 3];
  return (
    NAMES[ticks] ??
    (threeInTwo && `${threeInTwo} ${TRIPLET}`) ??
    (withHalf && `Dotted ${withHalf}`) ??
    ''
  );
};

const TICKS: Readonly<Record<NoteLength, number>> = {
  quarter: BEAT,
  eighth: BEAT / 2,
  sixteenth: BEAT / 4,
  thirtySecond: BEAT / 8,
};
/** How long a step can be. */
export const LENGTHS: readonly { readonly length: NoteLength; readonly name: string }[] = (
  ['quarter', 'eighth', 'sixteenth', 'thirtySecond'] as const
).map((length) => ({ length, name: lengthName(TICKS[length]) }));

/** How long a step is until somebody says something else. */
export const FIRST_GRID: Grid = { length: 'sixteenth', triplet: false };

/** How long a step is. Three triplets take the time of two. */
export const ticksIn = ({ length, triplet }: Grid) =>
  triplet ? (TICKS[length] * 2) / 3 : TICKS[length];

export const gridText = (grid: Grid) => lengthName(ticksIn(grid));

/** Every length there is, for a knob: from long to short, each with its triplet behind it. */
export const ALL_GRIDS: readonly Grid[] = LENGTHS.flatMap(({ length }) =>
  [false, true].map((triplet) => ({ length, triplet })),
);
export const isSameGrid = (one: Grid, other: Grid) =>
  one.length === other.length && one.triplet === other.triplet;
