import type { Deck } from './deck';
import { gridText } from './lengths';
import type { Grid } from './types/Grid';
import type { NoteLength } from './types/NoteLength';

type Around = {
  readonly deck: Pick<Deck, 'repeat'>;
  readonly say: (text: string) => void;
};

/** Hold to repeat. It is for playing, so no song has it, and it is off when the app begins. */
export const createRepeating = ({ deck, say }: Around) => {
  let isOn = $state(false);
  let grid = $state.raw<Grid>({ length: 'sixteenth', triplet: false });
  const text = $derived(isOn ? gridText(grid) : '');
  const tell = () => {
    deck.repeat(isOn ? grid : null);
  };
  const change = (next: Partial<Grid>) => {
    isOn = true;
    grid = { ...grid, ...next };
    tell();
  };
  const turnOff = () => {
    isOn = false;
    tell();
  };
  return {
    get isOn() {
      return isOn;
    },
    get grid() {
      return grid;
    },
    /** How often it repeats, or nothing while it does not. */
    get text() {
      return text;
    },
    choose: (length: NoteLength) => {
      change({ length });
    },
    toggleTriplet: () => {
      change({ triplet: !grid.triplet });
    },
    turnOff,
    /** For a button: it goes on with the length of the last time. */
    toggle: () => {
      if (isOn) turnOff();
      else change({});
      say(`Hold to repeat: ${text || 'Off'}`);
    },
    /** A new speaker does not know it yet. */
    tell,
  };
};

/** All that is different about playing now, in a few words. */
export const playingText = (easy: string, repeat: string, words: string) =>
  [easy, repeat && `hold to repeat ${repeat}`, words].filter(Boolean).join(', ');
/** The same where there is only room for one of them. */
export const playingNote = (easy: string, repeat: string, words: string) => {
  const all = [
    easy && 'Keys are easier',
    repeat && 'hold to repeat is on',
    words && 'next word is on',
  ].filter(Boolean);
  return all.length > 1 ? all.join(', ') : playingText(easy, repeat, words);
};
