import type { Deck } from './deck';
import type { Grid } from './types/Grid';
import type { NoteLength } from './types/NoteLength';

export const LENGTHS: readonly { readonly length: NoteLength; readonly name: string }[] = [
  { length: 'quarter', name: 'Quarter' },
  { length: 'eighth', name: 'Eighth' },
  { length: 'sixteenth', name: '16th' },
  { length: 'thirtySecond', name: '32nd' },
];
export const TRIPLET = 'Triplet';

/** Such as "16th" or "16th Triplet". */
export const gridText = ({ length, triplet }: Grid) =>
  [LENGTHS.find((it) => it.length === length)?.name, ...(triplet ? [TRIPLET] : [])].join(' ');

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
export const playingText = (easy: string, repeat: string) =>
  [easy, repeat && `hold to repeat ${repeat}`].filter(Boolean).join(', ');
/** The same where there is only room for one of them. */
export const playingNote = (easy: string, repeat: string) =>
  easy && repeat ? 'Keys are easier, hold to repeat is on' : playingText(easy, repeat);
