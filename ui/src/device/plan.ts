import { PLANNED_DECK as deck } from './decks';
import { thickness } from './fit';
import { type Area, type Box, CASE, type Item } from './measurements';

/**
 * How the planned deck is built: what is inside, the sockets in its edges, its screws and its openings.
 * `x` and `y` begin at the top left of the front, `z` right behind the front.
 */
type Edge = 'back' | 'front' | 'left' | 'right';
/** A socket or a switch in an edge. The back edge is the one far from the player. */
export type Port = {
  readonly name: string;
  readonly use: string;
  readonly edge: Edge;
  /** Its middle, from the left on the back and the front edge and from the back on the others. */
  readonly at: number;
  readonly opening: readonly [width: number, height: number];
  readonly isRound?: boolean;
  /** How far its two M3 screws are apart. Without them a nut or a snap holds it. */
  readonly screws?: number;
  /** What stays outside, and how far its two screws are apart, across and down. */
  readonly plate?: Pick<Area, 'width' | 'height'> & { readonly screws: readonly [number, number] };
  /** How far the two brass nuts for a module are apart. */
  readonly nuts?: number;
  /** The room it needs behind the wall. */
  readonly room: readonly [width: number, height: number, depth: number];
  readonly size: Item['size'];
};

/** For the small plug of headphones, and for MIDI. */
const SMALL_JACK = {
  opening: [8, 8],
  isRound: true,
  room: [12, 12, 17],
  size: 'guess',
} as const;
/** For the big plug (6.35 mm) of amps, instruments and most synths. */
const BIG_JACK = {
  opening: [11, 11],
  isRound: true,
  room: [16, 16, 30],
  size: 'guess',
} as const;
/**
 * The plug of microphones, which locks. Only its round body goes through the wall, its plate and
 * two screws in opposite corners stay outside. That is why it fits below the screen.
 */
const XLR = {
  opening: [24, 24],
  isRound: true,
  plate: { width: 26, height: 31, screws: [19, 24] },
  room: [26, 24, 30],
  size: 'guess',
} as const;
/** With 18 mm between the screws, as SparkFun sells it. */
const USB_C = { opening: [10.5, 4.6], screws: 18, room: [24, 12, 25], size: 'guess' } as const;
/** Power and data in one socket, and a brass nut on each side of it that holds the module. */
const MODULE = { at: 113, ...USB_C, nuts: 36 } as const;

export const PORTS: readonly Port[] = [
  { name: 'Mic in', use: 'A microphone to sing or to sample', edge: 'back', at: 18, ...XLR },
  { name: 'Line in', use: 'An instrument or a phone, stereo', edge: 'back', at: 40, ...BIG_JACK },
  {
    name: 'Out left',
    use: 'An amp, a sound system, a DJ mixer',
    edge: 'back',
    at: 57,
    ...BIG_JACK,
  },
  {
    name: 'Out right',
    use: 'An amp, a sound system, a DJ mixer',
    edge: 'back',
    at: 74,
    ...BIG_JACK,
  },
  { name: 'Pedal 1', use: 'A foot pedal: record, hold, next', edge: 'back', at: 91, ...BIG_JACK },
  { name: 'Pedal 2', use: 'Another one, or one that fades', edge: 'back', at: 108, ...BIG_JACK },
  { name: 'MIDI in', use: 'Follow another instrument', edge: 'back', at: 124, ...SMALL_JACK },
  { name: 'MIDI out', use: 'Lead another instrument', edge: 'back', at: 139, ...SMALL_JACK },
  { name: 'USB', use: 'A DJ controller or a keyboard', edge: 'back', at: 158, ...USB_C },
  { name: 'Computer', use: 'Songs, and to play a computer', edge: 'back', at: 183, ...USB_C },
  { name: 'Power', use: 'Charging, also while it plays', edge: 'back', at: 208, ...USB_C },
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
  { name: 'Module left', use: 'Such as the theremin', edge: 'left', ...MODULE },
  { name: 'Module right', use: 'Such as the strum plate', edge: 'right', ...MODULE },
];

/** What can be hooked on to the deck. It lies against the edge and must not cover another socket. */
export type Module = {
  readonly name: string;
  readonly edge: 'left' | 'right';
  readonly y: number;
  readonly width: number;
  readonly height: number;
};
export const MODULES: readonly Module[] = [
  { name: 'Theremin', edge: 'left', y: 82, width: 60, height: 100 },
  { name: 'Strum plate', edge: 'right', y: 34, width: 60, height: 120 },
];
/** Behind the screen, in the middle of the edge. */
export const PORT_DEPTH = 20.5;

/** Room in an edge, right behind the wall. */
const behind = (edge: Edge, at: number, [wide, deep]: readonly [number, number]) => {
  const first = at - wide / 2;
  if (edge === 'back') return { x: first, y: CASE.wall, width: wide, height: deep };
  if (edge === 'front')
    return { x: first, y: deck.height - CASE.wall - deep, width: wide, height: deep };
  const x = edge === 'left' ? CASE.wall : deck.width - CASE.wall - deep;
  return { x, y: first, width: deep, height: wide };
};

const roomFor = ({ name, edge, at, room: [wide, high, deep], size }: Port): Item => {
  const z = PORT_DEPTH - high / 2;
  return {
    name,
    ...behind(edge, at, [wide, deep]),
    z,
    depth: high,
    shape: 'square',
    opening: 'none',
    size,
  };
};

const part = (name: string, box: Box, size: Item['size'] = 'guess'): Item => ({
  name,
  ...box,
  shape: 'square',
  opening: 'none',
  size,
});

/** A brass nut sits in a block behind the wall, so that a module does not pull on its plug. */
const NUT_BLOCK = { wide: 8, deep: 9 } as const;
export const NUTS: readonly (Item & Pick<Port, 'edge' | 'at'>)[] = PORTS.flatMap(
  ({ name, edge, at, nuts }) =>
    nuts
      ? [-1, 1].map((side) => {
          const { wide, deep } = NUT_BLOCK;
          const middle = at + (side * nuts) / 2;
          const box = { z: PORT_DEPTH - wide / 2, depth: wide };
          return {
            ...part(`Nut, ${name.toLowerCase()}`, {
              ...behind(edge, middle, [wide, deep]),
              ...box,
            }),
            edge,
            at: middle,
          };
        })
      : [],
);

/** From the front to the inside of the bottom. */
const INSIDE = 35;
/** Behind the pads and their board. Its chip looks down, at the heat sink. */
const PI = { x: 226, y: 5, z: 10, width: 56.5, height: 85.6, depth: 19 } as const;
const SPEAKER = { y: 149, z: 0, width: 20, height: 30, depth: 5.2 } as const;
export const SPEAKERS: readonly Item[] = [
  part('Left speaker', { x: 14, ...SPEAKER }, 'known'),
  part('Right speaker', { x: deck.width - 14 - SPEAKER.width, ...SPEAKER }, 'known'),
];
export const MICROPHONE = part('Microphone', {
  x: 234,
  y: 27,
  z: 0,
  width: 10,
  height: 8,
  depth: 4,
});

const POST = 7;
/** Screws from below hold the front at these places. Hooks hold it at the back edge. */
export const POSTS: readonly Item[] = [
  [9, 142],
  [9, 181.5],
  [206.5, 66],
  [278, 142],
  [278, 181.5],
].map(([x = 0, y = 0], at) => ({
  ...part(`Screw ${String(at + 1)}`, {
    x: x - POST / 2,
    y: y - POST / 2,
    z: 0,
    width: POST,
    height: POST,
    depth: INSIDE,
  }),
  shape: 'round',
}));
/** Rubber, so that air gets below the case. */
export const FOOT = { across: 14, height: 5 } as const;
export const FEET: readonly (readonly [x: number, y: number])[] = [
  [22, 11],
  [deck.width - 22, 11],
  [22, deck.height - 24],
  [deck.width - 22, deck.height - 24],
];
/** Their middles on the back edge. */
export const HOOKS: readonly number[] = [40, 110, 180, 245];
export const HOOK = { width: 14, z: 5.5, height: 2 } as const;

export const PARTS: readonly Item[] = [
  part('Raspberry Pi 4', PI),
  // A block of metal between the chip and the bottom. The case is aluminium, so all of it takes the heat.
  part('Heat sink', { ...PI, z: PI.z + PI.depth, depth: INSIDE - PI.z - PI.depth }),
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
  part('Battery, 4 cells', { x: 55, y: 42, z: 11, width: 100, height: 72, depth: 22 }),
  // Keeps the warmth of the bottom away from the battery.
  part('Insulation', { x: 55, y: 42, z: 33, width: 100, height: 72, depth: 2 }),
  // Only if the case alone is not enough.
  part('Room for a fan', { x: 200.5, y: 34, z: 13, width: 25, height: 25, depth: 10 }),
  part('Board for charging', { x: 160, y: 42, z: 15, width: 40, height: 60, depth: 12 }),
  part('Pico', { x: 113, y: 154, z: 12, width: 51, height: 21, depth: 5 }, 'known'),
  // An M.2 one with its USB board, on the bottom, so that it can be changed when the case is open.
  part('SSD', { x: 108, y: 116, z: 23, width: 100, height: 36, depth: 10 }),
  // The Pi has too few USB sockets for the SSD, the Pico, the modules and the one outside.
  part('USB hub', { x: 153, y: 118, z: 11, width: 55, height: 30, depth: 10 }),
  ...SPEAKERS,
  MICROPHONE,
];

/** Rows of slots that let warm air out: in the back edge behind the Pi, and below it. */
type Slots = Area & { readonly count: number; readonly step: number };
export const EDGE_SLOTS: Slots = { x: 228, y: 0, width: 3, height: 16, count: 9, step: 6 };
export const BOTTOM_SLOTS: Slots = { x: 230, y: 20, width: 3, height: 55, count: 9, step: 6 };
export const slotsOf = ({ count, step, ...slot }: Slots): readonly Area[] =>
  Array.from({ length: count }, (_, at) => ({ ...slot, x: slot.x + at * step }));

/** Small round holes in the front, above a speaker or a microphone. */
export type Hole = { readonly x: number; readonly y: number; readonly across: number };
const grille = ({ x, y, width, height }: Area, step: number, across: number): readonly Hole[] => {
  const [columns, rows] = [Math.floor(width / step), Math.floor(height / step)];
  const [left, top] = [(width - (columns - 1) * step) / 2, (height - (rows - 1) * step) / 2];
  return Array.from({ length: columns * rows }, (_, at) => ({
    x: x + left + (at % columns) * step,
    y: y + top + Math.floor(at / columns) * step,
    across,
  }));
};
export const SOUND_HOLES: readonly Hole[] = [
  ...SPEAKERS.flatMap((speaker) => grille(speaker, 4, 2.2)),
  {
    x: MICROPHONE.x + MICROPHONE.width / 2,
    y: MICROPHONE.y + MICROPHONE.height / 2,
    across: 1.6,
  },
];

/** What is joined to what inside, by a cable. */
type Kind = 'sound' | 'data' | 'power';
export const WIRES: readonly (readonly [from: string, to: string, kind: Kind])[] = [
  ['Mic in', 'Audio board', 'sound'],
  ['Line in', 'Audio board', 'sound'],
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
  ['Module left', 'USB hub', 'data'],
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

const inside: readonly Item[] = [...PARTS, ...PORTS.map(roomFor), ...NUTS, ...POSTS];
export const PLAN = {
  deck,
  inside,
  items: [...deck.front, ...inside],
  thickness: thickness([...deck.front, ...inside]),
} as const;
