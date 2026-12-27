import type { Deck } from './deck';
import { inRange } from './notes';

type Outline = readonly (readonly [low: number, high: number])[];

/** How many lines are drawn. More can't be told apart on the screen. */
const LINES = 400;
/** How much of what is seen a step to the side goes. */
const STEP = 0.5;
/** Where a place comes that was not seen, so that what follows it is seen too. */
const EARLY = 0.1;
/** Somebody can look at a sample as closely as this part of a second, across the whole screen. */
const CLOSEST = 0.02;

/** What is seen of the waveform of a sample: all of it, or a part that is made larger. */
export const createViewing = (deck: Deck) => {
  let id = $state<number | undefined>();
  let seconds = $state(1);
  let from = $state(0);
  let to = $state(1);
  let outline = $state.raw<Outline>([]);
  /** The last one that was asked for. An answer that comes late is not drawn. */
  let asked: unknown;

  const width = $derived(to - from);
  const isSeen = (place: number) => place >= from && place < to;
  const least = $derived(Math.min(CLOSEST / Math.max(seconds, CLOSEST), 1));
  const look = async () => {
    if (id === undefined) return;
    const mine = {};
    asked = mine;
    const next = await deck.outline(id, from, to, LINES);
    if (asked === mine) outline = next;
  };
  const goTo = (next: number, wide: number) => {
    const size = inRange(wide, least, 1);
    from = inRange(next, 0, 1 - size);
    to = from + size;
    return look();
  };

  return {
    get outline() {
      return outline;
    },
    get from() {
      return from;
    },
    get to() {
      return to;
    },
    get isAll() {
      return width >= 1;
    },
    get isClosest() {
      return width <= least * 1.001;
    },
    /** Looks at another sample, all of it. The same one stays as it is. */
    show: (next: number, long: number) => {
      if (next === id) return look();
      id = next;
      seconds = long;
      return goTo(0, 1);
    },
    /** Makes it larger or smaller. This place, from 0 to 1 of the whole sample, stays in view. */
    zoom: (by: number, around: number) => {
      const wide = inRange(width * by, least, 1);
      return goTo(around - (isSeen(around) ? (around - from) / width : EARLY) * wide, wide);
    },
    /** Goes to a place, unless it is seen already. */
    comeTo: (place: number) =>
      isSeen(place) ? Promise.resolve() : goTo(place - EARLY * width, width),
    move: (by: -1 | 1) => goTo(from + by * width * STEP, width),
    /** Where a place of the sample is on the screen, from 0 to 1. It can also be beside it. */
    shownAt: (place: number) => (place - from) / width,
    /** Which place of the sample is there on the screen. */
    placeAt: (right: number) => inRange(from + right * width),
  };
};

export type Viewing = ReturnType<typeof createViewing>;
