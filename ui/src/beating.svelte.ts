import { beatOf, beatSteps, elsewhere, pagesOf, showing } from './hits';
import { ALL_GRIDS, FIRST_GRID, gridText, isSameGrid, ticksIn } from './lengths';
import { inRange } from './notes';
import type { Tape } from './tape.svelte';

/** Which steps the page of the beat shows. That changes no note, and no song has it. */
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
    /** To longer steps, or to shorter ones. It stays at the same moment. */
    gridBy: (by: number) => {
      const at = ALL_GRIDS.findIndex((one) => isSameGrid(one, grid));
      const from = page?.from ?? 0;
      grid = ALL_GRIDS[inRange(at + by, 0, ALL_GRIDS.length - 1)] ?? grid;
      wantedPage = pagesOf(grid).findLastIndex((one) => one.from <= from);
    },
    /** More steps than fit on one page go on more of them. */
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
    /** How many steps are in one row. */
    get columns() {
      return page?.columns ?? 1;
    },
    /** The steps of this page, with what a sound plays on them. */
    stepsOf: (part: number) =>
      beatSteps(beatOf(tape.song, part), ticks).filter(
        ({ at }) => page && at >= page.from && at < page.to,
      ),
    /** Says which notes of these sounds are not on the steps that are shown. */
    missedBy: (parts: readonly number[]) => {
      const beat = parts.flatMap((part) => beatOf(tape.song, part));
      const texts = [page && elsewhere(beat, grid, page), showing(beat, grid)];
      return texts.filter(Boolean).join('. ') || undefined;
    },
  };
};

export type Beating = ReturnType<typeof createBeating>;
