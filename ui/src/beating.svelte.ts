import { beatOf, beatSteps, elsewhere, isStepNow, pagesOf, showing } from './hits';
import { ALL_GRIDS, BEAT, FIRST_GRID, gridText, isSameGrid, ticksIn } from './lengths';
import { inRange } from './notes';
import type { Tape } from './tape.svelte';

export const createBeating = (tape: Pick<Tape, 'song' | 'step'>) => {
  let grid = $state.raw(FIRST_GRID);
  let wantedPage = $state(0);
  const ticks = $derived(ticksIn(grid));
  const pages = $derived(pagesOf(grid));
  const page = $derived(pages[inRange(wantedPage, 0, pages.length - 1)]);

  return {
    get ticks() {
      return ticks;
    },
    get gridText() {
      return gridText(grid);
    },
    gridBy: (by: number) => {
      const at = ALL_GRIDS.findIndex((one) => isSameGrid(one, grid));
      const from = page?.from ?? 0;
      grid = ALL_GRIDS[inRange(at + by, 0, ALL_GRIDS.length - 1)] ?? grid;
      wantedPage = pagesOf(grid).findLastIndex((one) => one.from <= from);
    },
    get hasPages() {
      return pages.length > 1;
    },
    get pageText() {
      return page?.name ?? '';
    },
    get canGo() {
      return { back: wantedPage > 0, on: wantedPage < pages.length - 1 };
    },
    turnPage: (by: number) => {
      wantedPage = inRange(wantedPage + by, 0, pages.length - 1);
    },
    get columns() {
      return page?.columns ?? 1;
    },
    stepsOf: (part: number) =>
      beatSteps(beatOf(tape.song, part), ticks)
        .filter(({ at }) => page && at >= page.from && at < page.to)
        .map((one) => ({
          ...one,
          isStrong: one.at % BEAT === 0,
          isNow: isStepNow(one, ticks, tape.step),
        })),
    missedBy: (parts: readonly number[]) => {
      const beat = parts.flatMap((part) => beatOf(tape.song, part));
      const texts = [page && elsewhere(beat, grid, page), showing(beat, grid)];
      return texts.filter(Boolean).join('. ') || undefined;
    },
  };
};

export type Beating = ReturnType<typeof createBeating>;
