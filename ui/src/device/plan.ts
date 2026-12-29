import type { DeckSize } from './decks';
import { thickness } from './fit';
import { type Area, type Box, CASE, type Item } from './measurements';

/**
 * How a deck is built: what is inside, the sockets in its edges, its screws and its openings.
 * designs.ts says which decks there are.
 * `x` and `y` begin at the top left of the front, `z` right behind the front.
 */
export type Edge = 'back' | 'front' | 'left' | 'right';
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
  /** How much further from the front than the other sockets, when it is too high for the room there. */
  readonly lower?: number;
  /** How far the two brass nuts for a module are apart. */
  readonly nuts?: number;
  /** The room it needs behind the wall. */
  readonly room: readonly [width: number, height: number, depth: number];
  readonly size: Item['size'];
};

/** For the small plug of headphones, and for MIDI. */
export const SMALL_JACK = {
  opening: [8, 8],
  isRound: true,
  room: [12, 12, 17],
  size: 'guess',
} as const;
/** For the big plug (6.35 mm) of amps, instruments and most synths. */
export const BIG_JACK = {
  opening: [11, 11],
  isRound: true,
  room: [16, 16, 30],
  size: 'guess',
} as const;
/**
 * The plug of microphones, which locks. Only its round body goes through the wall, its plate and
 * two screws in opposite corners stay outside. That is why it fits below the screen.
 */
export const XLR = {
  opening: [24, 24],
  isRound: true,
  plate: { width: 26, height: 31, screws: [19, 24] },
  room: [26, 24, 30],
  size: 'guess',
} as const;
/** With 18 mm between the screws, as SparkFun sells it. */
export const USB_C = {
  opening: [10.5, 4.6],
  screws: 18,
  room: [24, 12, 25],
  size: 'guess',
} as const;
/** Power and data in one socket, and a brass nut on each side of it that holds the module. */
export const MODULE = { at: 113, ...USB_C, nuts: 36 } as const;

/** What can be hooked on to the deck. It lies against the edge and must not cover another socket. */
export type Module = {
  readonly name: string;
  readonly edge: 'left' | 'right';
  readonly y: number;
  readonly width: number;
  readonly height: number;
};
/** Behind the screen, in the middle of the edge. */
export const PORT_DEPTH = 20.5;

/** Room in an edge, right behind the wall. */
const behind = (
  deck: DeckSize,
  edge: Edge,
  at: number,
  [wide, deep]: readonly [number, number],
) => {
  const first = at - wide / 2;
  if (edge === 'back') return { x: first, y: CASE.wall, width: wide, height: deep };
  if (edge === 'front')
    return { x: first, y: deck.height - CASE.wall - deep, width: wide, height: deep };
  const x = edge === 'left' ? CASE.wall : deck.width - CASE.wall - deep;
  return { x, y: first, width: deep, height: wide };
};

/** How far behind the front the middle of a socket is. */
export const depthOf = ({ lower = 0 }: Pick<Port, 'lower'>) => PORT_DEPTH + lower;
const roomFor = (deck: DeckSize, port: Port): Item => {
  const {
    name,
    edge,
    at,
    room: [wide, high, deep],
    size,
  } = port;
  const z = depthOf(port) - high / 2;
  return {
    name,
    ...behind(deck, edge, at, [wide, deep]),
    z,
    depth: high,
    shape: 'square',
    opening: 'none',
    size,
  };
};

export const part = (name: string, box: Box, size: Item['size'] = 'guess'): Item => ({
  name,
  ...box,
  shape: 'square',
  opening: 'none',
  size,
});

/** A brass nut sits in a block behind the wall, so that a module does not pull on its plug. */
const NUT_BLOCK = { wide: 8, deep: 9 } as const;
export type Nut = Item & Pick<Port, 'edge' | 'at'>;
const nutsOf = (deck: DeckSize, { name, edge, at, nuts }: Port): readonly Nut[] => {
  const { wide, deep } = NUT_BLOCK;
  const sides = nuts ? [-nuts / 2, nuts / 2] : [];
  return sides.map((side) => ({
    ...part(`Nut, ${name.toLowerCase()}`, {
      ...behind(deck, edge, at + side, [wide, deep]),
      z: PORT_DEPTH - wide / 2,
      depth: wide,
    }),
    edge,
    at: at + side,
  }));
};

/** Behind the pads and their board. Its chip looks down, at the heat sink. */
export const PI = { x: 226, y: 5, z: 10, width: 56.5, height: 85.6, depth: 19 } as const;
const SPEAKER = { y: 147, z: 0, width: 20, height: 30, depth: 5.2 } as const;
const speakersOf = ({ width }: DeckSize): readonly Item[] => [
  part('Left speaker', { x: 4, ...SPEAKER }, 'known'),
  part('Right speaker', { x: width - 4 - SPEAKER.width, ...SPEAKER }, 'known'),
];
const microphoneOf = ({ microphone = { x: 234, y: 27 } }: DeckSize) =>
  part('Microphone', { ...microphone, z: 0, width: 10, height: 8, depth: 4 });

const POST = 7;
/** Screws from below hold the front at these places. Hooks hold it at the back edge. */
const postsOf = ({ width }: DeckSize, inside: number): readonly Item[] =>
  [
    [9, 142],
    [9, 181.5],
    [206.5, 66],
    [width - 9.1, 142],
    [width - 9.1, 181.5],
  ].map(([x = 0, y = 0], at) => ({
    ...part(`Screw ${String(at + 1)}`, {
      x: x - POST / 2,
      y: y - POST / 2,
      z: 0,
      width: POST,
      height: POST,
      depth: inside,
    }),
    shape: 'round',
  }));
/** Rubber, so that air gets below the case. */
export const FOOT = { across: 14, height: 5 } as const;
type Place = readonly [x: number, y: number];
const feetOf = ({ width, height }: DeckSize): readonly Place[] => [
  [22, 11],
  [width - 22, 11],
  [22, height - 24],
  [width - 22, height - 24],
];
/** Their middles on the back edge. */
const HOOKS: readonly number[] = [40, 110, 180, 245];
export const HOOK = { width: 14, z: 5.5, height: 2 } as const;

/** Rows of slots that let warm air out: in the back edge behind the Pi, and below it. */
type Slots = Area & { readonly count: number; readonly step: number };
const EDGE_SLOTS: Slots = { x: 228, y: 0, width: 3, height: 16, count: 9, step: 6 };
const BOTTOM_SLOTS: Slots = { x: 230, y: 20, width: 3, height: 55, count: 9, step: 6 };
const slotsOf = ({ count, step, ...slot }: Slots, right: number): readonly Area[] =>
  Array.from({ length: count }, (_, at) => ({ ...slot, x: slot.x + right + at * step }));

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
const soundHolesOf = (deck: DeckSize): readonly Hole[] => {
  const { x, y, width, height } = microphoneOf(deck);
  return [
    ...speakersOf(deck).flatMap((speaker) => grille(speaker, 4, 2.2)),
    { x: x + width / 2, y: y + height / 2, across: 1.6 },
  ];
};

/** What is joined to what inside, by a cable. */
type Kind = 'sound' | 'data' | 'power';
export type Wire = readonly [from: string, to: string, kind: Kind];

/** What is different from deck to deck. */
export type Design = {
  /** Part of the names of its files. */
  readonly id: string;
  readonly title: string;
  readonly deck: DeckSize;
  /** From the front to the inside of the bottom. */
  readonly inside: number;
  readonly ports: readonly Port[];
  readonly parts: readonly Item[];
  readonly wires: readonly Wire[];
  readonly modules: readonly Module[];
  /** How much further to the right the Pi is, with the slots for its air. */
  readonly piRight?: number;
  /** Hooks of the back edge, besides the ones every deck has. */
  readonly hooks?: readonly number[];
};

/** Everything that follows from a design. */
export const planOf = (design: Design) => {
  const { deck, ports, hooks = [], piRight = 0 } = design;
  const parts = [...design.parts, ...speakersOf(deck), microphoneOf(deck)];
  const nuts = ports.flatMap((port) => nutsOf(deck, port));
  const posts = postsOf(deck, design.inside);
  const sockets = ports.map((port) => roomFor(deck, port));
  const inside: readonly Item[] = [...parts, ...sockets, ...nuts, ...posts];
  const items = [...deck.front, ...inside];
  return {
    ...design,
    parts,
    nuts,
    posts,
    sockets,
    inside,
    items,
    feet: feetOf(deck),
    hooks: [...HOOKS, ...hooks],
    soundHoles: soundHolesOf(deck),
    edgeSlots: slotsOf(EDGE_SLOTS, piRight),
    bottomSlots: slotsOf(BOTTOM_SLOTS, piRight),
    thickness: thickness(items),
  };
};
export type Plan = ReturnType<typeof planOf>;
