import type { Tape } from './tape.svelte';

export const createHold = (tape: Pick<Tape, 'playing'>) => {
  let isHeld = $derived<boolean>(tape.playing && false);
  return {
    get isHeld() {
      return isHeld;
    },
    hold: () => {
      isHeld = true;
    },
    letGo: () => {
      isHeld = false;
    },
  };
};
