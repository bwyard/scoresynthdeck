import { inRange } from './notes';
import { roundOf, TICKS_IN_BAR } from './song';
import { noteAt, type Hand, placeOfNote } from './theremin';
import type { Layer } from './types/Layer';
import type { Point } from './types/Point';
import type { Song } from './types/Song';

/** How loud a line is without a pen that knows how hard it presses. */
const STEADY = 0.7;
const SOFTEST = 0.05;
/** The bit of `buttons` for the back of a pen. */
const BACK_OF_PEN = 32;
/** How far an eraser reaches to both sides, as a part of the loop. */
const REACH = 0.01;

/** How hard a pen presses, and whether it is the back of it. Null without a pen. */
export type Pen = readonly [pressure: number, isEraser: boolean] | null;

/** Somewhere in the field, from 0 to 1 to the right and up. */
export type Place = Hand;

export const lengthOf = ({ bars }: Song) => bars * TICKS_IN_BAR;

/** The lines of a layer as they are heard in its part. A layer that is shorter has them in every round. */
export const linesIn = (layer: Pick<Layer, 'bars' | 'lines'>, song: Pick<Song, 'bars'>) => {
  if (layer.bars === null) return layer.lines;
  const round = roundOf(layer, song) * TICKS_IN_BAR;
  const heard = layer.lines
    .map((line) => line.filter(({ at }) => at <= round))
    .filter((line) => line.length > 1);
  const begins = Array.from(
    { length: Math.ceil((song.bars * TICKS_IN_BAR) / round) },
    (_, nth) => nth * round,
  );
  return begins.flatMap((begin) =>
    heard.map((line) => line.map((point) => ({ ...point, at: point.at + begin }))),
  );
};

/**
 * The pen that made an event. The browser says it, except on Linux: there every pen looks like a mouse,
 * and the deck tells about it.
 */
export const penIn = (
  { pointerType, pressure, buttons }: Pick<PointerEvent, 'pointerType' | 'pressure' | 'buttons'>,
  told: Pen,
): Pen => (pointerType === 'pen' ? [pressure, (buttons & BACK_OF_PEN) !== 0] : told);

export const loudnessOf = (pen: Pen) => (pen ? SOFTEST + (1 - SOFTEST) * inRange(pen[0]) : STEADY);

/** Nearer to the closest note, but not all the way, so that a line still glides. */
export const pulled = (pitch: number) => {
  const note = Math.round(pitch);
  const off = pitch - note;
  return note + off * (2 * off) ** 2;
};

export const pointAt = (
  { right, up }: Place,
  loop: { readonly length: number; readonly volume: number; readonly toNotes: boolean },
): Point => {
  const pitch = noteAt({ right: up, up: 0 });
  return {
    at: Math.round(inRange(right) * loop.length),
    pitch: loop.toNotes ? pulled(pitch) : pitch,
    volume: loop.volume,
  };
};

/** The part of the loop that an eraser went over, from 0 to 1. */
export const rubbed = (places: readonly Place[]) => {
  const rights = places.map(({ right }) => right);
  return {
    from: inRange(Math.min(...rights) - REACH),
    to: inRange(Math.max(...rights) + REACH),
  };
};

export type Piece = {
  readonly from: readonly [x: number, y: number];
  readonly to: readonly [x: number, y: number];
  readonly volume: number;
};

/** The straight pieces of a line, in parts of the field from its top left corner. */
export const piecesOf = (line: readonly Point[], length: number): readonly Piece[] => {
  const place = ({ at, pitch }: Point) => [at / length, 1 - placeOfNote(pitch)] as const;
  return line.slice(1).flatMap((point, at) => {
    const before = line[at];
    if (!before) return [];
    const volume = (before.volume + point.volume) / 2;
    return [{ from: place(before), to: place(point), volume }];
  });
};
