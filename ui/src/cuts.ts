import { inRange } from './notes';
import { SAMPLE } from './samples';
import type { Cut } from './types/Cut';
import type { Part } from './types/Part';

export type Piece = { readonly from: number; readonly to: number };
type Range = readonly [from: number, to: number];

/** More than this can't be told apart. The engine finds no more either. */
export const MOST_PIECES = 64;
/** Two lines are never closer than this, in parts of the sample. */
const CLOSEST = 0.00005;
/** A piece fades out this quickly after its key, from 0 to 1 as on the knob. */
const FADE = 0.2;

/** Every line begins a piece, which goes on to the next line. */
export const piecesOf = (starts: readonly number[], end: number): readonly Piece[] =>
  starts.map((from, at) => ({ from, to: starts[at + 1] ?? end }));

export const equalParts = ([from, to]: Range, count: number): readonly number[] =>
  Array.from({ length: count }, (_, at) => from + ((to - from) * at) / count);

/** The lines after one is dragged. It stays between its neighbours. */
export const moved = (
  starts: readonly number[],
  line: number,
  place: number,
  [from, to]: Range,
) => {
  const least = line === 0 ? from : (starts[line - 1] ?? from) + CLOSEST;
  const most = (starts[line + 1] ?? to) - CLOSEST;
  return starts.with(line, inRange(place, least, Math.max(least, most)));
};

export const withLine = (starts: readonly number[], place: number, [from, to]: Range) => {
  const isFree = starts.every((start) => Math.abs(start - place) > CLOSEST);
  const isInside = place > from && place < to - CLOSEST;
  const hasRoom = starts.length < MOST_PIECES;
  return isFree && isInside && hasRoom ? [...starts, place].toSorted((a, b) => a - b) : starts;
};

export const withoutLine = (starts: readonly number[], line: number) => starts.toSpliced(line, 1);

type Asked = {
  readonly part: Part;
  readonly cut: Cut;
  readonly pieces: readonly Piece[];
  /** How many pieces come before them. */
  readonly first: number;
};
/** This part as it plays each piece: once, as it was recorded. */
export const padsFor = ({ part, cut, pieces, first }: Asked): readonly Part[] =>
  pieces.map(({ from, to }, at) => ({
    ...part,
    sound: SAMPLE,
    note: cut.root,
    knobs: [from, to, 0, FADE],
    sample: { ...cut, play: 'once', piece: first + at + 1 },
  }));
