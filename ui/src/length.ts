import { STEPS, TICKS_IN_BAR } from './song';
import type { Change } from './types/Change';
import type { Layer } from './types/Layer';
import type { Song } from './types/Song';

const SECONDS_IN_BAR = 240;

export const secondsOf = (bars: number, tempo: number) =>
  ((bars * SECONDS_IN_BAR) / tempo).toFixed(1);

type Timed = Pick<Song, 'bars' | 'tempo' | 'grows'>;
/** The loop as boxes, one for each bar: how many, which one plays, and how much of it is over. */
export type Boxed = {
  readonly count: number;
  readonly at: number | null;
  readonly part: number;
  readonly seconds: string;
};

/** Anything that goes round and can get another length: a part, or a layer such as a kept loop. */
export type Loop = {
  /** Which one it is. Another one never takes its place. */
  readonly key: string;
  readonly bars: number;
  readonly most: number;
  /** What can end up outside of it. */
  readonly layers: readonly Layer[];
  readonly change: (bars: number) => Change;
  readonly isBusy: () => boolean;
};

/** The first recording has as many boxes as it has filled until now. */
export const boxesOf = ({ bars, tempo, grows }: Timed, step: number | null): Boxed => {
  const now = step === null || step < 0 ? null : step;
  const at = now === null ? null : Math.floor(now / STEPS);
  const part = now === null ? 0 : (now % STEPS) / STEPS;
  if (!grows) return { count: bars, at, part, seconds: secondsOf(bars, tempo) };
  return {
    count: (at ?? 0) + 1,
    at,
    part,
    seconds: secondsOf(now === null ? 0 : (now + 1) / STEPS, tempo),
  };
};

type Bars = { readonly bars: number };
const endOf = ({ bars }: Bars) => bars * TICKS_IN_BAR;
/** Notes that are hidden because their layer is short are not outside of the loop. */
const outsideOf = (layer: Layer, song: Bars) =>
  layer.notes.filter(({ at }) => at >= endOf(song) && at < (layer.bars ?? Infinity) * TICKS_IN_BAR)
    .length;
const isLonger = ({ sung, lines }: Layer, song: Bars) =>
  Math.max(sung ?? 0, ...lines.map((line) => line.at(-1)?.at ?? 0)) > endOf(song);

/** What is not heard any more because the loop is too short for it, in words. */
export const outsideText = (song: Pick<Loop, 'bars' | 'layers'>) => {
  const count = song.layers.reduce((sum, layer) => sum + outsideOf(layer, song), 0);
  if (count === 1) return '1 note is outside now. Undo brings it back.';
  if (count > 1) return `${String(count)} notes are outside now. Undo brings them back.`;
  return song.layers.some((layer) => isLonger(layer, song))
    ? 'A part of it is outside now. Undo brings it back.'
    : undefined;
};
