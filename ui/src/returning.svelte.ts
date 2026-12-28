import type { Deck } from './deck';
import { type Before, isSameSound } from './mine';
import type { Place } from './ready';
import { cutOf } from './samples';
import type { Dressed } from './types/Dressed';
import type { Part } from './types/Part';
import type { Song } from './types/Song';

/** What a part was called, and where it came from. */
type From = {
  readonly name: string | undefined;
  readonly place: Place | undefined;
  readonly before: Before | undefined;
};
type Had = From & { readonly part: Part };

type Around = {
  readonly deck: Pick<Deck, 'play' | 'dress' | 'useSample'>;
  readonly song: () => Song;
  readonly selected: () => number;
  readonly parts: () => readonly Part[];
  /** Whether the list of sounds is open. */
  readonly isLooking: () => boolean;
  readonly now: (part: number) => From;
  readonly say: (message: string) => void;
  readonly wear: (dressed: Dressed) => void;
  readonly onback: (at: number, had: Had) => void;
};

/**
 * Brings back what a part had when the list of sounds was opened, with its knobs, its shape and its movement. A sound
 * is on as soon as it is touched, so somebody who only looks around needs one way back, after however many.
 */
export const createReturning = (around: Around) => {
  const { deck, song, selected, parts, isLooking, now, say, wear, onback } = around;
  let had = $state.raw<Readonly<Record<number, Had>>>({});

  const old = $derived.by(() => {
    const [before, part] = [had[selected()], parts()[selected()]];
    return before && part && !isSameSound(before.part, part) ? before : undefined;
  });
  /** The song lets go of a sample that nothing plays, so it may have to get it again. */
  const giveBack = async (at: number, part: Part) => {
    const id = cutOf(part)?.id;
    if (id === undefined) {
      deck.play({ kind: 'part', part: at, to: part });
      return;
    }
    if (!song().samples.some((sample) => sample.id === id)) wear(await deck.useSample(id, at));
    wear(await deck.dress([[at, part]]));
  };

  return {
    /** What the chosen part goes back to, when it plays something else now. */
    get name() {
      return old && (old.name ?? 'the old sound');
    },
    /** Before a part gets another sound. Only the first time counts. */
    remember: () => {
      const at = selected();
      const part = parts()[at];
      if (isLooking() && part) had = { [at]: { part, ...now(at) }, ...had };
    },
    forget: () => {
      had = {};
    },
    goBack: async () => {
      if (!old) return;
      const [at, from] = [selected(), old];
      try {
        await giveBack(at, from.part);
        onback(at, from);
      } catch (problem) {
        say(`Not back: ${String(problem)}`);
      }
    },
  };
};
