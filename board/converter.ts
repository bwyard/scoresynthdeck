import { ADC, DACS, HEADPHONE_FILTERS, OWN_CLOCK } from './converters';
import type { Item, Place } from './item';
import { AMP_AMPLIFIERS, AMP_SOCKET, MAIN_AMPLIFIERS, MAIN_SOCKETS } from './outputs';
import { FROM_PI, PLUGS, SILENCE, TESTS, TO_BOARDS } from './plugs';
import { CLEAN, GUARD, SWITCHER, THREE_VOLT } from './supplies';

/**
 * The converter board: its size, and all groups together. What is in a group, what is connected to what, and where it
 * is, is in the file of the group. Why it is like this is in docs/audio-board-why.md.
 */
export const SIZE = { width: 120, height: 76 } as const;
export const LAYERS = 4;
/** For M2.5, without metal around them: the board may touch the case in one place only, and that is a wire. */
export const HOLES = { diameter: 2.7, x: 56, y: 34 } as const;
/** Bare round marks for the machine that places the parts. Not a mirror image of each other, so it sees a wrong turn. */
export const MARKS: readonly Place[] = [
  [-49.5, -33],
  [50.5, -33.5],
  [30, 33],
];

/** The groups of the picture. */
export const BLOCKS = {
  Plugs: PLUGS,
  'Lines from the Pi': FROM_PI,
  'Silence until it is meant': SILENCE,
  '5 V, guarded': GUARD,
  '±7.5 V, switched': SWITCHER,
  '±6 V, clean': CLEAN,
  '3.3 V, three times': THREE_VOLT,
  'Converters out': DACS,
  'Converter in': ADC,
  'Own clock': OWN_CLOCK,
  'Headphone filters': HEADPHONE_FILTERS,
  'To other boards': TO_BOARDS,
  'Main amplifiers': MAIN_AMPLIFIERS,
  'XLR protection': MAIN_SOCKETS,
  'Amp amplifiers': AMP_AMPLIFIERS,
  'Amp protection': AMP_SOCKET,
  'Test points': TESTS,
} as const satisfies Record<string, readonly Item[]>;
export const ITEMS: readonly Item[] = Object.values(BLOCKS).flat();
