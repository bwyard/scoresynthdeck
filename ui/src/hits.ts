import { ALL_GRIDS, gridText, ticksIn } from './lengths';
import { isPlaying } from './listing';
import { ALWAYS, chanceText, onlySometimes } from './chance';
import { PIANO } from './parts';
import { isTune, stepInBar, STEP_TICKS, TICKS_IN_BAR } from './song';
import type { Grid } from './types/Grid';
import type { Song } from './types/Song';

export type Beaten = {
  readonly at: number;
  readonly note: number;
  readonly chance?: number;
};

export const beatOf = (
  { steps, between, special }: Pick<Song, 'steps' | 'between' | 'special'>,
  part: number,
): readonly Beaten[] => {
  const onSteps = (steps[part] ?? []).flatMap((note, step): readonly Beaten[] =>
    note === null ? [] : [{ at: step * STEP_TICKS, note }],
  );
  const others = between.filter((hit) => hit.part === part).map(({ at, note }) => ({ at, note }));
  const all = [...onSteps, ...others].toSorted((one, other) => one.at - other.at);
  const mine = special.filter((one) => one.part === part);
  return mine.length === 0
    ? all
    : all.map((one) => {
        const extra = mine.find(({ at }) => at === one.at)?.extra;
        return { ...one, ...onlySometimes(extra?.chance ?? ALWAYS) };
      });
};
export const notesIn = (beat: readonly Beaten[]) => beat.map(({ note }) => note);

export const playsTune = (song: Song, part: number, own: number | undefined) =>
  part === PIANO || isTune(notesIn(beatOf(song, part)), own);

export const hitAt = <Note extends number | null>(part: number, at: number, note: Note) =>
  at % STEP_TICKS === 0
    ? ({ kind: 'step', part, step: at / STEP_TICKS, note } as const)
    : ({ kind: 'hit', part, at, note } as const);
export const moveHit = (part: number, from: number, to: number) =>
  [from, to].every((at) => at % STEP_TICKS === 0)
    ? ({ kind: 'moveStep', part, from: from / STEP_TICKS, to: to / STEP_TICKS } as const)
    : ({ kind: 'moveHit', part, from, to } as const);

export type BeatStep = {
  readonly step: number;
  readonly at: number;
  readonly note: number | null;
  readonly chance?: number | undefined;
  readonly after: number;
};

/** A note on none of them is counted at the step before it. */
export const beatSteps = (beat: readonly Beaten[], ticks: number): readonly BeatStep[] =>
  Array.from({ length: TICKS_IN_BAR / ticks }, (_, step) => {
    const at = step * ticks;
    const mine = beat.find((one) => one.at === at);
    return {
      step,
      at,
      note: mine?.note ?? null,
      ...(mine?.chance === undefined ? {} : { chance: mine.chance }),
      after: beat.filter((one) => one.at > at && one.at < at + ticks).length,
    };
  });
const afterText = (after: number) => {
  if (after === 0) return '';
  return `, ${String(after)} ${after === 1 ? 'note' : 'notes'} after it`;
};
export const stepText = ({ chance, after }: Pick<BeatStep, 'chance' | 'after'>) =>
  `${chance === undefined ? '' : `, plays ${chanceText(chance)}`}${afterText(after)}`;

const BEATS = 4;
const MOST_ON_A_PAGE = 16;
const MOST_IN_A_ROW = 8;

export type BeatPage = {
  readonly name: string;
  readonly from: number;
  readonly to: number;
  readonly columns: number;
};
const beatsText = (first: number, count: number) =>
  count === 1
    ? `Beat ${String(first)}`
    : `Beats ${String(first)} ${count === 2 ? 'and' : 'to'} ${String(first + count - 1)}`;

export const pagesOf = (grid: Grid): readonly BeatPage[] => {
  const ticks = ticksIn(grid);
  const count = TICKS_IN_BAR / ticks;
  const pages = [1, 2, BEATS].find((pages) => count / pages <= MOST_ON_A_PAGE) ?? BEATS;
  const size = count / pages;
  const beats = BEATS / pages;
  return Array.from({ length: pages }, (_, page) => ({
    name: beatsText(page * beats + 1, beats),
    from: page * size * ticks,
    to: (page + 1) * size * ticks,
    columns: size > MOST_IN_A_ROW ? size / 2 : size,
  }));
};

const isOn = (beat: readonly Beaten[], grid: Grid) =>
  beat.every(({ at }) => at % ticksIn(grid) === 0);

export const showing = (beat: readonly Beaten[], grid: Grid) => {
  const missed = beat.filter(({ at }) => at % ticksIn(grid) !== 0).length;
  if (missed === 0) return undefined;
  const all = ALL_GRIDS.find((one) => isOn(beat, one));
  const count = missed === 1 ? '1 note' : `${String(missed)} notes`;
  return `${count} between the steps. See ${all ? gridText(all) : 'Notes in Layers'}`;
};

export const elsewhere = (beat: readonly Beaten[], grid: Grid, page: BeatPage) => {
  const isIn = ({ from, to }: BeatPage, { at }: Beaten) => at >= from && at < to;
  const others = beat.filter((one) => one.at % ticksIn(grid) === 0 && !isIn(page, one));
  if (others.length === 0) return undefined;
  const pages = pagesOf(grid).filter((one) => others.some((other) => isIn(one, other)));
  return `${String(others.length)} more in ${pages.map(({ name }) => name).join(', ')}`;
};

export const isStepNow = ({ step }: BeatStep, ticks: number, now: number | null) =>
  isPlaying({ step, ticks }, stepInBar(now));
