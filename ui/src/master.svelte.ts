import type { Deck } from './deck';
import { sliderOf } from './dials';
import { inRange } from './notes';
import { TURN } from './parts';

const VOLUME = { name: 'Volume', ends: ['Quiet', 'Loud'] as [string, string], choices: [] };

/**
 * How loud everything is. It belongs to this computer or deck, so no song changes it and Undo leaves it alone.
 * A knob that gets this as its job later only has to call `turnBy`.
 */
export const createMaster = (deck: Pick<Deck, 'volume'>) => {
  let value = $state(1);
  const turnTo = (next: number) => {
    value = inRange(next);
    deck.volume(value);
  };
  return {
    get dial() {
      return sliderOf(VOLUME, 0, value);
    },
    turnTo,
    turnBy: (clicks: number) => {
      turnTo(value + clicks * TURN);
    },
    /** What the deck says it is. */
    show: (now: number) => {
      value = now;
    },
  };
};
