import { type DeckSize, PLANNED_DECK, SHORTER_SLIDERS } from './decks';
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
import { allBy, at, type Changes, placed } from './places';

/**
 * The decks we can choose from. All have the same screen, keys, pads and knobs.
 * `separate` is the smallest, with a socket for each thing. `modules` has one combo socket and XLR outputs, and the
 * theremin and the strum plate hook on. `everything` has those two built in, and more outputs.
 */

/** For a microphone or a big plug, in one hole. Its maker says it goes in from behind. */
const COMBO = {
  opening: [24, 24],
  isRound: true,
  lower: 2.5,
  room: [27, 30, 25.4],
  size: 'guess',
} as const;

type Digital = Readonly<Record<'midi' | 'midiStep' | 'usb' | 'usbStep', number>>;
const digitalOf = ({ midi, midiStep, usb, usbStep }: Digital): readonly Port[] => [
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
  { name: 'Out left', use: 'An amp, a sound system', edge: 'back', at: 57, ...BIG_JACK },
  { name: 'Out right', use: 'An amp, a sound system', edge: 'back', at: 74, ...BIG_JACK },
  { name: 'Pedal 1', use: 'A foot pedal: record, hold, next', edge: 'back', at: 91, ...BIG_JACK },
  { name: 'Pedal 2', use: 'Another one, or one that fades', edge: 'back', at: 108, ...BIG_JACK },
  ...digitalOf({ midi: 124, midiStep: 15, usb: 158, usbStep: 25 }),
];
/**
 * One input for a microphone is enough: a second one is only needed to record two at once. An amp for instruments has
 * one input, so one output for it is enough too.
 */
const FIRST_FIVE: readonly Port[] = [
  { name: 'In', use: 'A microphone or an instrument', edge: 'back', at: 18, ...COMBO },
  { name: 'Line in', use: 'A synth or a phone, stereo', edge: 'back', at: 40, ...BIG_JACK },
  { name: 'XLR left', use: 'A sound system, a mixer', edge: 'back', at: 61.5, ...XLR },
  { name: 'XLR right', use: 'A sound system, a mixer', edge: 'back', at: 88, ...XLR },
  { name: 'Amp', use: 'An amp, left and right in one', edge: 'back', at: 109.5, ...BIG_JACK },
];
const WITH_MODULES: readonly Port[] = [
  ...FIRST_FIVE,
  { name: 'Pedals', use: 'One, or two with a splitter', edge: 'back', at: 126, ...BIG_JACK },
  ...digitalOf({ midi: 140.5, midiStep: 12.5, usb: 171.5, usbStep: 24.5 }),
];
const BUILT_IN_BACK: readonly Port[] = [
  ...FIRST_FIVE,
  { name: 'Pedal 1', use: 'A foot pedal: record, hold, next', edge: 'back', at: 126, ...BIG_JACK },
  { name: 'Pedal 2', use: 'Another one, or one that fades', edge: 'back', at: 142.5, ...BIG_JACK },
  ...digitalOf({ midi: 157, midiStep: 12.5, usb: 188, usbStep: 24.5 }),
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

/** The Pi and what has to be next to it. */
const aroundPi = (inside: number, piRight = 0): readonly Item[] => [
  part('Raspberry Pi 4', { ...PI, x: PI.x + piRight }),
  // A block of metal between the chip and the bottom. The case is aluminium, so all of it takes the heat.
  part('Heat sink', {
    ...PI,
    x: PI.x + piRight,
    z: PI.z + PI.depth,
    depth: inside - PI.z - PI.depth,
  }),
  part('Room for the USB plug of the Pico', {
    x: 213 + piRight,
    y: PI.y + PI.height,
    z: PI.z,
    width: 44,
    height: 35,
    depth: 17,
  }),
  // Only if the case alone is not enough.
  part('Room for a fan', { x: 200.5 + piRight, y: 34, z: 13, width: 25, height: 25, depth: 10 }),
];
const partsOf = (inside: number, piRight = 0): readonly Item[] => [
  ...aroundPi(inside, piRight),
  part('Audio board', { x: 40, y: 117, z: 16, width: 65, height: 56.5, depth: 17 }),
  // Four cells of the size 21700, next to each other.
  part('Battery, 4 cells', { x: 55, y: 42, z: inside - 24, width: 100, height: 72, depth: 22 }),
  // Keeps the warmth of the bottom away from the battery.
  part('Insulation', { x: 55, y: 42, z: inside - 2, width: 100, height: 72, depth: 2 }),
  part('Board for charging', { x: 160, y: 42, z: 15, width: 40, height: 60, depth: 12 }),
  part('Pico', { x: 113, y: 154, z: 12, width: 51, height: 21, depth: 5 }, 'known'),
  // An M.2 one with its USB board, on the bottom, so that it can be changed when the case is open.
  part('SSD', { x: 108, y: 116, z: 23, width: 100, height: 36, depth: 10 }),
  // The Pi has too few USB sockets for the SSD, the Pico, the modules and the one outside.
  part('USB hub', { x: 153, y: 118, z: 11, width: 55, height: 30, depth: 10 }),
];

/**
 * With an audio board of our own, made as three small ones. Each has 15 mm for its plugs and stands on spacers, both
 * in these sizes. The one for the microphone is next to its socket, and about 6 cm away from the board for charging
 * and 15 cm from the Pi, because those hum.
 */
const withOwnBoards = (inside: number, piRight: number): readonly Item[] => [
  ...aroundPi(inside, piRight),
  part('Mic board', { x: 3.5, y: 33.5, z: 28, width: 75, height: 90, depth: 17 }),
  part('Audio board', { x: 107.5, y: 107, z: 11, width: 71, height: 65, depth: 17 }),
  part('Output board', { x: 107.5, y: 107, z: 29, width: 71, height: 65, depth: 17 }),
  part('Battery, 4 cells', { x: 95, y: 33.5, z: inside - 24, width: 100, height: 72, depth: 22 }),
  part('Insulation', { x: 95, y: 33.5, z: inside - 2, width: 100, height: 72, depth: 2 }),
  part('Board for charging', { x: 136, y: 41.5, z: 9, width: 60, height: 40, depth: 12 }),
  part('Pico', { x: 68, y: 130, z: 24, width: 21, height: 51, depth: 5 }, 'known'),
  part('SSD', { x: 196, y: 71.5, z: inside - 10, width: 36, height: 100, depth: 10 }),
  part('USB hub', { x: 202, y: 6.5, z: 31, width: 30, height: 55, depth: 10 }),
];

const WIRES: readonly Wire[] = [
  ['Headphones 1', 'Audio board', 'sound'],
  ['Headphones 2', 'Audio board', 'sound'],
  ['Left speaker', 'Audio board', 'sound'],
  ['Right speaker', 'Audio board', 'sound'],
  ['Microphone', 'Audio board', 'sound'],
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
const analog = (names: readonly string[]) =>
  names.map((name): Wire => [name, 'Audio board', 'sound']);
const pedals = (names: readonly string[]) => names.map((name): Wire => [name, 'Pico', 'data']);
/** What goes to one of the other two boards, when the audio board is our own. */
const BOARD_OF: Readonly<Record<string, string>> = {
  In: 'Mic board',
  'Headphones 1': 'Output board',
  'Headphones 2': 'Output board',
  'Left speaker': 'Output board',
  'Right speaker': 'Output board',
  Microphone: 'Output board',
  'MIDI in': 'Output board',
  'MIDI out': 'Output board',
};
const toOwnBoards = ([from, to, kind]: Wire): Wire => [
  from,
  to === 'Audio board' ? (BOARD_OF[from] ?? to) : to,
  kind,
];
const LEFT_WIRE: Wire = ['Module left', 'USB hub', 'data'];

/** Wider on the right, for a plate to strum on the front. Its back edge has more sockets, so the Pi moves too. */
const WIDER = 41;
const PI_RIGHT = 24.5;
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
/** More room on the right. */
const widerBy = (more: number, front: readonly Item[] = []): DeckSize => ({
  ...PLANNED_DECK,
  width: PLANNED_DECK.width + more,
  front: [...PLANNED_DECK.front, ...front],
});
/**
 * An antenna is screwed in from outside, so that it can come off to carry the deck. Its socket has plastic around
 * it: an antenna that touches the metal case does not work.
 */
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
  part('Theremin board', { x: 209, y: 128, z: 14, width: 62, height: 35, depth: 18 }),
  // Gives the lights, the speakers and the USB hub their own 5 V, straight from the battery.
  part('Second power board', { x: 273, y: 134, z: 14, width: 25, height: 36, depth: 14 }),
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
  wires: [
    ...analog(['Mic in', 'Line in', 'Out left', 'Out right']),
    ...pedals(['Pedal 1', 'Pedal 2']),
    ...WIRES,
    LEFT_WIRE,
  ],
  modules: MODULES,
};
/**
 * Where the fixed buttons are. Play and Record are larger, and Octave + is above Octave −. The arrows need the room that
 * only `modules` has on the right.
 */
const BUTTON_SPOTS: Changes['spots'] = {
  Play: at(201, 5, 13, 13.5),
  Record: at(201, 20, 13, 13.5),
  Click: at(217, 5),
  Sounds: at(217, 18.5),
  Undo: at(232, 5),
  'Octave +': at(247, 5),
  'Octave −': at(247, 18.5),
};
const SCROLL: Item = {
  ...part('Scroll knob', { ...at(231, 23.5, 14, 14), z: 0, depth: 10 }),
  shape: 'round',
  opening: 'front',
};
const withPlaces = (deck: DeckSize): DeckSize => {
  const { screen, knobs, keys } = deck;
  const move = placed({
    spots: BUTTON_SPOTS,
    by: { ...allBy(deck.arrows, [10.9, 0]), ...allBy(deck.pads, [0, 8]) },
  });
  const [arrows, pads] = [deck.arrows.map(move), deck.pads.map(move)];
  const buttons = Object.keys(BUTTON_SPOTS)
    .flatMap((name) => deck.buttons.filter((button) => button.name === name))
    .map(move);
  return {
    ...deck,
    buttons,
    arrows,
    pads,
    sliders: SHORTER_SLIDERS,
    scroll: SCROLL,
    microphone: { x: 279, y: 50 },
    front: [screen, ...buttons, ...arrows, SCROLL, ...pads, ...knobs, ...keys, ...SHORTER_SLIDERS],
  };
};
/** Its back edge is a little too full for the size of the smallest one. */
const SLIGHTLY_WIDER = 9;
const PI_BESIDE = 7.5;
/** 8 mm more than with one bought board: the three of our own lie above each other and beside the battery. */
const OWN_BOARDS_INSIDE = COMBO_INSIDE + 8;
const modules: Design = {
  ...separate,
  id: 'modules',
  title: 'Theremin and strum plate hook on',
  deck: withPlaces(widerBy(SLIGHTLY_WIDER)),
  inside: OWN_BOARDS_INSIDE,
  piRight: PI_BESIDE,
  ports: [...WITH_MODULES, ...SIDES, MODULE_LEFT, MODULE_RIGHT],
  parts: withOwnBoards(OWN_BOARDS_INSIDE, PI_BESIDE),
  wires: [
    ...[...analog(['In', 'Line in', 'XLR left', 'XLR right', 'Amp']), ...WIRES].map(toOwnBoards),
    ['Mic board', 'Audio board', 'sound'],
    ['Output board', 'Audio board', 'sound'],
    ...pedals(['Pedals']),
    LEFT_WIRE,
  ],
};
const everything: Design = {
  ...modules,
  id: 'everything',
  title: 'Theremin and strum plate built in',
  inside: COMBO_INSIDE,
  deck: widerBy(WIDER, [STRUM]),
  ports: [...BUILT_IN_BACK, ...SIDES, ...ANTENNAS, MODULE_RIGHT],
  parts: [...partsOf(COMBO_INSIDE, PI_RIGHT), ...BUILT_IN],
  piRight: PI_RIGHT,
  wires: [
    ...analog(['In', 'Line in', 'XLR left', 'XLR right', 'Amp']),
    ...pedals(['Pedal 1', 'Pedal 2']),
    ...WIRES,
    ...BUILT_IN_WIRES,
  ],
  modules: [],
  hooks: [296],
};
export const PLANS = [separate, modules, everything].map(planOf);
