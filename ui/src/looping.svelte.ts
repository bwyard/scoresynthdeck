import { boxesOf, outsideText } from './length';
import { inRange } from './notes';
import { LOOPS } from './song';
import type { Tape } from './tape.svelte';

type Around = {
  readonly tape: Pick<Tape, 'song' | 'step' | 'recording' | 'listening' | 'tryEdit'>;
  readonly isLocked: () => boolean;
  readonly say: (message: string) => void;
};

const LONGEST = LOOPS.length;
/** After this many rounds without a touch, nobody needs the row for a new loop any more. */
const ROUNDS = 2;

/** How long the loop is: the box that opens for it, and the row right after the first recording. */
export const createLooping = ({ tape, isLocked, say }: Around) => {
  let isOpen = $state(false);
  /** Whether the last choice was a shorter loop, or one that the lock refused. */
  let last = $state<'shorter' | 'refused' | undefined>();
  let isNew = $state(false);
  let rounds = 0;
  let isTouched = false;
  let hasArrow = false;

  const text = $derived.by(() => {
    if (last === 'refused') return 'Locked. Only longer works.';
    return last === 'shorter' ? outsideText(tape.song) : undefined;
  });
  const choose = async (bars: number) => {
    const before = tape.song.bars;
    if (bars === before) return;
    const problem = await tape.tryEdit({ kind: 'bars', bars });
    if (problem !== undefined && !isLocked()) say(`Not done: ${problem}`);
    if (problem !== undefined) last = isLocked() ? 'refused' : undefined;
    else last = bars < before ? 'shorter' : undefined;
  };

  return {
    /** The loop as boxes, and how far it is. */
    get boxes() {
      return boxesOf(tape.song, tape.step);
    },
    get isOpen() {
      return isOpen;
    },
    /** What somebody has to know about the last choice, if there is something. */
    get text() {
      return text;
    },
    open: () => {
      last = undefined;
      isOpen = true;
    },
    close: () => {
      isOpen = false;
    },
    choose,
    /** Whether the loop was recorded just now, so that its length can be changed at once. */
    get isNew() {
      return isNew && !tape.recording && !tape.listening && tape.song.layers.length > 0;
    },
    begin: () => {
      isNew = true;
      rounds = 0;
      last = undefined;
    },
    by: async (by: number) => {
      await choose(inRange(tape.song.bars + by, 1, LONGEST));
      if (text !== undefined) say(text);
    },
    /** It stays while a finger or an arrow is on it, and is not in a hurry after that. */
    touch: (isDown: boolean) => {
      isTouched = isDown;
      rounds = 0;
    },
    point: (isThere: boolean) => {
      hasArrow = isThere && !isTouched;
    },
    /** Where the loop is. The row leaves when it began again often enough. */
    moveTo: (step: number) => {
      if (step === 0) rounds += 1;
      if (rounds > ROUNDS && !isTouched && !hasArrow) isNew = false;
    },
    leave: () => {
      isOpen = false;
      isNew = false;
      hasArrow = false;
    },
  };
};

export type Looping = ReturnType<typeof createLooping>;
