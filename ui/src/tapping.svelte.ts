import type { Deck } from './deck';
import type { Tapped } from './types/Tapped';

type Around = {
  readonly deck: Pick<Deck, 'tap' | 'pushSpeed'>;
  readonly say: (message: string) => void;
};

/** The deck lets go when it hears nothing of a push for two seconds, so that a window that hangs can't keep it. */
const AGAIN = 500;
const ENOUGH = 4;

export const TAP = 'Tap tempo';
/** What moves the tempo a little as long as it is held. */
export const PUSHES = [
  { how: -1, name: 'Nudge slower' },
  { how: 1, name: 'Nudge faster' },
] as const;

const tappedText = ({ count, tempo }: Tapped) =>
  tempo === null
    ? `${String(ENOUGH - count)} more ${ENOUGH - count === 1 ? 'tap' : 'taps'}`
    : `Tempo ${String(tempo)}. More taps make it more exact`;

/** The tempo by hand: tapped with the music, or pushed a little while a button is held. */
export const createTapping = ({ deck, say }: Around) => {
  let pushing = $state(0);
  let timer: ReturnType<typeof setInterval> | undefined;

  return {
    /** 1 while it is pushed faster, -1 while it is slower. */
    get pushing() {
      return pushing;
    },
    /** With the moment of the touch itself, in milliseconds, because the window can be late. */
    tap: (at: number) => {
      deck.tap(at / 1000);
    },
    tapped: (news: Tapped) => {
      say(tappedText(news));
    },
    lean: (how: number) => {
      clearInterval(timer);
      if (how === pushing && how === 0) return;
      pushing = how;
      deck.pushSpeed(how);
      if (how === 0) return;
      timer = setInterval(() => {
        deck.pushSpeed(how);
      }, AGAIN);
    },
  };
};
