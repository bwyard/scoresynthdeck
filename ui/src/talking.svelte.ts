import type { Deck } from './deck';

/** What a robot voice says. It is for playing, so no song has it, and it is off when the app begins. */
export const createTalking = (deck: Pick<Deck, 'nextWords'>) => {
  let isOn = $state(false);
  const text = $derived(isOn ? 'robot voice says the next word' : '');
  /** A new speaker does not know it yet. */
  const tell = () => {
    deck.nextWords(isOn);
  };
  return {
    get isOn() {
      return isOn;
    },
    get text() {
      return text;
    },
    turn: (on: boolean) => {
      isOn = on;
      tell();
    },
    tell,
  };
};
