import { boxesOf, type Loop, outsideText } from './length';
import { inRange } from './notes';
import { LOOPS, stepInRound } from './song';
import type { Tape } from './tape.svelte';

type Around = {
  readonly tape: Pick<Tape, 'song' | 'step' | 'recording' | 'listening' | 'tryEdit'>;
  /** A layer with a length of its own, when one is chosen. */
  readonly layer: () => Loop | undefined;
  readonly isLocked: () => boolean;
  readonly say: (message: string) => void;
};

const LONGEST = LOOPS.length;
/** After this many rounds without a touch, nobody needs the row for a new loop any more. */
const ROUNDS = 2;

const canGet = (loop: Loop | undefined, bars: number): loop is Loop =>
  loop !== undefined && bars !== loop.bars && bars <= loop.most && !loop.isBusy();

/** How long the loop is: the box that opens for it, and the row right after the first recording. */
export const createLooping = ({ tape, layer, isLocked, say }: Around) => {
  let isOpen = $state(false);
  /** The layer that the box was opened for. Without one it is for the part. */
  let opened = $state<string | undefined>();
  const part: Loop = $derived({
    key: 'part',
    bars: tape.song.bars,
    most: LONGEST,
    layers: tape.song.layers,
    change: (bars: number) => ({ kind: 'bars', bars }),
    isBusy: () => false,
  });
  const chosen = $derived.by((): Loop | undefined => {
    if (opened === undefined) return part;
    const loop = layer();
    return loop?.key === opened ? loop : undefined;
  });
  const boxesFor = (loop: Loop) =>
    loop === part
      ? boxesOf(tape.song, tape.step)
      : boxesOf(
          { bars: loop.bars, tempo: tape.song.tempo, grows: false },
          stepInRound(tape.step, loop.bars),
        );
  /** Whether the last choice was a shorter loop, or one that the lock refused. */
  let last = $state<'shorter' | 'refused' | undefined>();
  let isNew = $state(false);
  let rounds = 0;
  let isTouched = false;
  let hasArrow = false;

  const text = $derived.by(() => {
    if (last === 'refused') return 'Locked. Only longer works.';
    return last === 'shorter' && chosen ? outsideText(chosen) : undefined;
  });
  const choose = async (bars: number) => {
    const loop = chosen;
    if (!canGet(loop, bars)) return;
    const before = loop.bars;
    const problem = await tape.tryEdit(loop.change(bars));
    if (problem !== undefined && !isLocked()) say(`Not done: ${problem}`);
    if (problem !== undefined) last = isLocked() ? 'refused' : undefined;
    else last = bars < before ? 'shorter' : undefined;
  };

  return {
    /** The open part as boxes, and how far it is. */
    get boxes() {
      return boxesFor(part);
    },
    get layerBoxes() {
      const loop = layer();
      return loop && boxesFor(loop);
    },
    /** What the open box is for. */
    get chosen() {
      const loop = chosen ?? part;
      return { ...loop, boxes: boxesFor(loop) };
    },
    get isOpen() {
      return isOpen && chosen !== undefined;
    },
    /** What somebody has to know about the last choice, if there is something. */
    get text() {
      return text;
    },
    open: (what: 'part' | 'layer' = 'part') => {
      opened = what === 'layer' ? layer()?.key : undefined;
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
      opened = undefined;
      isNew = true;
      rounds = 0;
      last = undefined;
    },
    by: async (by: number) => {
      opened = undefined;
      await choose(inRange(part.bars + by, 1, LONGEST));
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
