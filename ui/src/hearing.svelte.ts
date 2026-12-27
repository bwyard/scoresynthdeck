import { type Cursor } from './cursor';
import { isSameShown, type Shown } from './listing';

/** Plays from a line, and lets only one layer or beat be heard. */
export const createHearing = (cursor: Cursor, place: () => number) => {
  const { tape, inTurn } = cursor;
  let isAlone = $state(false);
  let told: Shown | null = null;

  return {
    /** Plays from this line, the part or the whole song. Says whether it began. */
    playFrom: () =>
      inTurn(async () => {
        if (cursor.isBusy()) return false;
        await tape.runFrom(cursor.spot().step * cursor.ticks(), place());
        return true;
      }),
    /** Whether only what is shown is heard. */
    get isAlone() {
      return isAlone && !tape.isWhole;
    },
    /** The whole song has other layers in every part, so this is only for the part that goes round. */
    toggleAlone: () =>
      inTurn(async () => {
        if (cursor.isBusy()) return;
        const next = !isAlone || tape.isWhole;
        if (next && tape.isWhole) await tape.play('part');
        isAlone = next;
        cursor.say(next ? 'Now only this is heard' : 'Now everything is heard');
      }),
    toggleWhole: () => inTurn(() => tape.play(tape.isWhole ? 'part' : 'whole')),
    hearAll: () => {
      isAlone = false;
    },
    /** Tells the deck, when it is something else than the last time. */
    tell: () => {
      const next = isAlone ? cursor.shown() : null;
      if (next === told || (next && told && isSameShown(next, told))) return;
      told = next;
      tape.playOnly(next);
    },
  };
};
