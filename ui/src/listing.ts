import { BEAT, lengthName } from './lengths';
import { STEP_TICKS, STEPS, TICKS_IN_BAR } from './song';
import type { Beaten } from './hits';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
import type { Track } from './types/Track';
import { onlySometimes } from './chance';

export type Shown = Readonly<Track>;

export const isSameShown = (one: Shown, other: Shown) =>
  one.kind === 'layer'
    ? other.kind === 'layer' && one.layer === other.layer
    : other.kind === 'beat' && one.part === other.part;

/** Those of the beat have no loudness and no length of their own. */
export type Listed = {
  readonly note: number;
  readonly index?: number;
  readonly at?: number;
  readonly loudness?: number;
  readonly length?: number;
  readonly sound?: string;
  readonly part?: number;
  readonly chance?: number;
  readonly late?: string;
};
export type Row = {
  readonly step: number;
  readonly ticks: number;
  readonly nth: number;
  readonly played?: Listed;
};
export type Spot = Pick<Row, 'step' | 'nth'>;
const BEATS = 4;
export const GRIDS: readonly number[] = [1, 2, 3, 4, 6, 8, 12, 16];
export const FIRST_GRID = GRIDS.indexOf(STEPS / BEATS);
export const ticksOf = (grid: number) => BEAT / (GRIDS[grid] ?? 1);
export const gridText = (grid: number) => lengthName(ticksOf(grid));

/** A note stays under the step before it, so the list is in the order of time. */
export const lateText = (at: number, ticks = STEP_TICKS) => {
  const late = (at % ticks) / ticks;
  if (late === 0) return undefined;
  return late <= 0.5 ? 'a bit late' : 'very late';
};

/** After the last step comes the first, because the loop goes round. */
export const straight = (at: number, bars: number, ticks = STEP_TICKS) =>
  (Math.floor((at + ticks / 2 - 1) / ticks) * ticks) % (bars * TICKS_IN_BAR);

const listed = (note: Note, index: number, showsSound: boolean, ticks: number): Listed => {
  const late = lateText(note.at, ticks);
  return {
    note: note.note,
    index,
    at: note.at,
    loudness: note.loudness,
    length: note.length / ticks,
    part: note.part,
    ...(showsSound ? { sound: note.sound } : {}),
    ...onlySometimes(note.chance),
    ...(late ? { late } : {}),
  };
};

const rowsFrom = (
  count: number,
  ticks: number,
  on: (step: number) => readonly Listed[],
): readonly Row[] =>
  Array.from({ length: count }, (_, step) => step).flatMap((step): readonly Row[] => {
    const here = on(step);
    return here.length > 0
      ? here.map((played, nth) => ({ step, ticks, nth, played }))
      : [{ step, ticks, nth: 0 }];
  });

export const inTime = (notes: readonly Note[]) =>
  notes
    .map((note, index) => ({ note, index }))
    .toSorted((one, other) => one.note.at - other.note.at);

export const layerRows = ({ notes, sounds }: Layer, bars: number, ticks = STEP_TICKS) => {
  const all = inTime(notes);
  return rowsFrom((bars * TICKS_IN_BAR) / ticks, ticks, (step) =>
    all
      .filter(({ note }) => Math.floor(note.at / ticks) === step)
      .map(({ note, index }) => listed(note, index, sounds.length > 1, ticks)),
  );
};

export const beatRows = (beat: readonly Beaten[], ticks = STEP_TICKS) =>
  rowsFrom(TICKS_IN_BAR / ticks, ticks, (step) =>
    beat
      .filter(({ at }) => Math.floor(at / ticks) === step)
      .map((one): Listed => {
        const late = lateText(one.at, ticks);
        return { ...one, ...(late ? { late } : {}) };
      }),
  );

export const lastStepOf = (rows: readonly Row[]) => rows.at(-1)?.step ?? 0;

/** Which line somebody is at. When a note is gone, that is the one beside it. */
export const rowAt = (rows: readonly Row[], { step, nth }: Spot) =>
  Math.max(
    rows.findLastIndex((row) => row.step < step || (row.step === step && row.nth <= nth)),
    0,
  );

export type When = Pick<Row, 'step' | 'ticks'>;
export const barOf = ({ step, ticks }: When) => Math.floor((step * ticks) / TICKS_IN_BAR) + 1;
export const stepInBarOf = ({ step, ticks }: When) => (step % (TICKS_IN_BAR / ticks)) + 1;
export const isBeat = ({ step, ticks }: When) => (step * ticks) % BEAT === 0;

/** The steps of the song can be longer or shorter than these. */
export const isPlaying = ({ step, ticks }: When, now: number | null) => {
  if (now === null || now < 0) return false;
  const from = now * STEP_TICKS;
  const first = Math.ceil(from / ticks) * ticks;
  const at = step * ticks;
  if (first >= from + STEP_TICKS) return at === first - ticks;
  return at >= from && at < from + STEP_TICKS;
};
