import type { Grid } from './types/Grid';
import type { NoteLength } from './types/NoteLength';

/** How long a step is. These words are the same everywhere. */
export const LENGTHS: readonly { readonly length: NoteLength; readonly name: string }[] = [
  { length: 'quarter', name: 'Quarter' },
  { length: 'eighth', name: 'Eighth' },
  { length: 'sixteenth', name: '16th' },
  { length: 'thirtySecond', name: '32nd' },
];
export const TRIPLET = 'Triplet';

const TICKS: Readonly<Record<NoteLength, number>> = {
  quarter: 960,
  eighth: 480,
  sixteenth: 240,
  thirtySecond: 120,
};
/** How long a step is. Three triplets take the time of two. */
export const ticksIn = ({ length, triplet }: Grid) =>
  triplet ? (TICKS[length] * 2) / 3 : TICKS[length];

/** Such as "16th" or "16th Triplet". */
export const gridText = ({ length, triplet }: Grid) =>
  [LENGTHS.find((it) => it.length === length)?.name, ...(triplet ? [TRIPLET] : [])].join(' ');

/** Every length there is, for a knob: from long to short, each with its triplet behind it. */
export const ALL_GRIDS: readonly Grid[] = LENGTHS.flatMap(({ length }) =>
  [false, true].map((triplet) => ({ length, triplet })),
);
export const isSameGrid = (one: Grid, other: Grid) =>
  one.length === other.length && one.triplet === other.triplet;
