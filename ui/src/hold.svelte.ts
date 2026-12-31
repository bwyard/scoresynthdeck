import type { Tape } from './tape.svelte';

/** Whether a page stays where it is while the song plays. It follows again after the next Play. */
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
