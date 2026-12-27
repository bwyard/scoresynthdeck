import { type DeckSize, PLANNED_DECK } from './decks';
import type { Item } from './measurements';
import {
  BIG_JACK,
  type Design,
  MODULE,
  type Module,
  part,
  PI,
  planOf,
  type Port,
  SMALL_JACK,
  USB_C,
  type Wire,
  XLR,
} from './plan';

/**
 * The decks we can choose from. All have the same screen, keys, pads and knobs.
 * `separate` has a socket for each thing, `combo` has two that take a microphone or an instrument, and
 * `everything` also has the theremin and the strum plate built in.
 */

/** For a microphone or a big plug, in one hole. Its maker says it goes in from behind. */
const COMBO = {
  opening: [24, 24],
  isRound: true,
  lower: 2.5,
  room: [27, 30, 25.4],
  size: 'guess',
} as const;

const OUTPUT = 'An amp, a sound system, a DJ mixer';
type Places = Readonly<
  Record<'left' | 'right' | 'pedals' | 'midi' | 'usb', number> & {
    pedal: number;
    midiStep: number;
    usbStep: number;
  }
>;
/** The sockets of the back edge that every deck has. Only their places are different. */
const backOf = ({
  left,
  right,
  pedals,
  pedal,
  midi,
  midiStep,
  usb,
  usbStep,
}: Places): readonly Port[] => [
  { name: 'Out left', use: OUTPUT, edge: 'back', at: left, ...BIG_JACK },
  { name: 'Out right', use: OUTPUT, edge: 'back', at: right, ...BIG_JACK },
  {
    name: 'Pedal 1',
    use: 'A foot pedal: record, hold, next',
    edge: 'back',
    at: pedals,
    ...BIG_JACK,
  },
  {
    name: 'Pedal 2',
    use: 'Another one, or one that fades',
    edge: 'back',
    at: pedals + pedal,
    ...BIG_JACK,
  },
  { name: 'MIDI in', use: 'Follow another instrument', edge: 'back', at: midi, ...SMALL_JACK },
  {
    name: 'MIDI out',
    use: 'Lead another instrument',
    edge: 'back',
    at: midi + midiStep,
    ...SMALL_JACK,
  },
  { name: 'USB', use: 'A DJ controller or a keyboard', edge: 'back', at: usb, ...USB_C },
  {
    name: 'Computer',
    use: 'Songs, and to play a computer',
    edge: 'back',
    at: usb + usbStep,
    ...USB_C,
  },
  {
    name: 'Power',
    use: 'Charging, also while it plays',
    edge: 'back',
    at: usb + 2 * usbStep,
    ...USB_C,
  },
];
const SEPARATE: readonly Port[] = [
  { name: 'Mic in', use: 'A microphone to sing or to sample', edge: 'back', at: 18, ...XLR },
  { name: 'Line in', use: 'An instrument or a phone, stereo', edge: 'back', at: 40, ...BIG_JACK },
  ...backOf({
    left: 57,
    right: 74,
    pedals: 91,
    pedal: 17,
    midi: 124,
    midiStep: 15,
    usb: 158,
    usbStep: 25,
  }),
];
const COMBOS: readonly Port[] = [
  { name: 'In 1', use: 'A microphone or an instrument', edge: 'back', at: 18, ...COMBO },
  { name: 'In 2', use: 'The same. Both together: stereo', edge: 'back', at: 45.5, ...COMBO },
  ...backOf({
    left: 67.5,
    right: 84,
    pedals: 100.5,
    pedal: 16.5,
    midi: 131.5,
    midiStep: 12.5,
    usb: 162.5,
    usbStep: 24.5,
  }),
];
const SIDES: readonly Port[] = [
  {
    name: 'On and off',
    use: 'Hold it, so that nothing is lost',
    edge: 'right',
    at: 166,
    opening: [12, 12],
    isRound: true,
    room: [15, 15, 22],
    size: 'guess',
  },
  {
    name: 'SD card',
    use: 'Songs and samples',
    edge: 'left',
    at: 50,
    opening: [26, 3.5],
    room: [30, 6, 45],
    size: 'guess',
  },
  { name: 'Headphones 1', use: 'When it is on a table', edge: 'front', at: 26, ...SMALL_JACK },
  {
    name: 'Headphones 2',
    use: 'On a lap, or a second person',
    edge: 'left',
    at: 72,
    ...SMALL_JACK,
  },
];
const MODULE_LEFT: Port = {
  name: 'Module left',
  use: 'Such as the theremin',
  edge: 'left',
  ...MODULE,
};
const MODULE_RIGHT: Port = {
  name: 'Module right',
  use: 'Such as the strum plate',
  edge: 'right',
  ...MODULE,
};

export const MODULES: readonly Module[] = [
  { name: 'Theremin', edge: 'left', y: 82, width: 60, height: 100 },
  { name: 'Strum plate', edge: 'right', y: 34, width: 60, height: 120 },
];

const partsOf = (inside: number): readonly Item[] => [
  part('Raspberry Pi 4', PI),
  // A block of metal between the chip and the bottom. The case is aluminium, so all of it takes the heat.
  part('Heat sink', { ...PI, z: PI.z + PI.depth, depth: inside - PI.z - PI.depth }),
  part('Audio board', { x: 40, y: 117, z: 16, width: 65, height: 56.5, depth: 17 }),
  part('Room for the USB plug of the Pico', {
    x: 213,
    y: PI.y + PI.height,
    z: PI.z,
    width: 44,
    height: 35,
    depth: 17,
  }),
  // Four cells of the size 21700, next to each other.
  part('Battery, 4 cells', { x: 55, y: 42, z: inside - 24, width: 100, height: 72, depth: 22 }),
  // Keeps the warmth of the bottom away from the battery.
  part('Insulation', { x: 55, y: 42, z: inside - 2, width: 100, height: 72, depth: 2 }),
  // Only if the case alone is not enough.
  part('Room for a fan', { x: 200.5, y: 34, z: 13, width: 25, height: 25, depth: 10 }),
  part('Board for charging', { x: 160, y: 42, z: 15, width: 40, height: 60, depth: 12 }),
  part('Pico', { x: 113, y: 154, z: 12, width: 51, height: 21, depth: 5 }, 'known'),
  // An M.2 one with its USB board, on the bottom, so that it can be changed when the case is open.
  part('SSD', { x: 108, y: 116, z: 23, width: 100, height: 36, depth: 10 }),
  // The Pi has too few USB sockets for the SSD, the Pico, the modules and the one outside.
  part('USB hub', { x: 153, y: 118, z: 11, width: 55, height: 30, depth: 10 }),
];

const WIRES: readonly Wire[] = [
  ['Out left', 'Audio board', 'sound'],
  ['Out right', 'Audio board', 'sound'],
  ['Headphones 1', 'Audio board', 'sound'],
  ['Headphones 2', 'Audio board', 'sound'],
  ['Left speaker', 'Audio board', 'sound'],
  ['Right speaker', 'Audio board', 'sound'],
  ['Microphone', 'Audio board', 'sound'],
  ['Pedal 1', 'Pico', 'data'],
  ['Pedal 2', 'Pico', 'data'],
  ['MIDI in', 'Audio board', 'data'],
  ['MIDI out', 'Audio board', 'data'],
  ['SD card', 'USB hub', 'data'],
  ['Module right', 'USB hub', 'data'],
  ['Pico', 'USB hub', 'data'],
  ['USB', 'USB hub', 'data'],
  ['USB hub', 'Raspberry Pi 4', 'data'],
  ['SSD', 'Raspberry Pi 4', 'data'],
  ['Audio board', 'Raspberry Pi 4', 'data'],
  ['Computer', 'Raspberry Pi 4', 'data'],
  ['Power', 'Board for charging', 'power'],
  ['Battery, 4 cells', 'Board for charging', 'power'],
  ['Board for charging', 'Raspberry Pi 4', 'power'],
  // Not through the Pi: all its USB sockets together give only 1.2 A.
  ['Board for charging', 'USB hub', 'power'],
  ['On and off', 'Board for charging', 'power'],
];
const inputs = (names: readonly string[]) =>
  names.map((name): Wire => [name, 'Audio board', 'sound']);
const LEFT_WIRE: Wire = ['Module left', 'USB hub', 'data'];

/** Wider on the right, for a plate to strum on the front. The theremin is below it. */
const WIDER = 36;
const STRUM: Item = {
  ...part('Strum plate', {
    x: PLANNED_DECK.width + 3,
    y: 14,
    z: 0,
    width: 24,
    height: 124,
    depth: 5,
  }),
  opening: 'front',
};
const wide: DeckSize = {
  ...PLANNED_DECK,
  width: PLANNED_DECK.width + WIDER,
  front: [...PLANNED_DECK.front, STRUM],
};
/** An antenna is screwed in from outside, so that it can come off to carry the deck. */
const ANTENNA = { opening: [9, 9], isRound: true, room: [14, 14, 18], size: 'guess' } as const;
const ANTENNAS: readonly Port[] = [
  { name: 'Note antenna', use: 'The theremin: high or low', edge: 'right', at: 16, ...ANTENNA },
  {
    name: 'Loudness antenna',
    use: 'The theremin: loud or soft',
    edge: 'left',
    at: 113,
    ...ANTENNA,
  },
];
const COMBO_INSIDE = 38;
const BUILT_IN: readonly Item[] = [
  part('Theremin board', { x: 285, y: 26, z: 14, width: 35, height: 62, depth: 18 }),
  // Gives the lights, the speakers and the USB hub their own 5 V, straight from the battery.
  part('Second power board', { x: 262, y: 134, z: 14, width: 25, height: 36, depth: 14 }),
];
const BUILT_IN_WIRES: readonly Wire[] = [
  ['Note antenna', 'Theremin board', 'sound'],
  ['Loudness antenna', 'Theremin board', 'sound'],
  ['Theremin board', 'USB hub', 'data'],
  ['Strum plate', 'USB hub', 'data'],
  ['Battery, 4 cells', 'Second power board', 'power'],
  ['Second power board', 'USB hub', 'power'],
];

const separate: Design = {
  id: 'separate',
  title: 'A socket for each thing',
  deck: PLANNED_DECK,
  inside: 35,
  ports: [...SEPARATE, ...SIDES, MODULE_LEFT, MODULE_RIGHT],
  parts: partsOf(35),
  wires: [...inputs(['Mic in', 'Line in']), ...WIRES, LEFT_WIRE],
  modules: MODULES,
};
const combo: Design = {
  ...separate,
  id: 'combo',
  title: 'Two sockets for a microphone or an instrument',
  inside: COMBO_INSIDE,
  ports: [...COMBOS, ...SIDES, MODULE_LEFT, MODULE_RIGHT],
  parts: partsOf(COMBO_INSIDE),
  wires: [...inputs(['In 1', 'In 2']), ...WIRES, LEFT_WIRE],
};
const everything: Design = {
  ...combo,
  id: 'everything',
  title: 'Theremin and strum plate built in',
  deck: wide,
  ports: [...COMBOS, ...SIDES, ...ANTENNAS, MODULE_RIGHT],
  parts: [...partsOf(COMBO_INSIDE), ...BUILT_IN],
  wires: [...inputs(['In 1', 'In 2']), ...WIRES, ...BUILT_IN_WIRES],
  modules: [],
  hooks: [296],
};
export const PLANS = [separate, combo, everything].map(planOf);
