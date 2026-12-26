import { type Arrow, ARROWS } from '../steer';

/** All sizes are in millimetres. `x` and `y` begin at the top left of the front, `z` at the front. */
export type Box = {
  readonly x: number;
  readonly y: number;
  readonly z: number;
  readonly width: number;
  readonly height: number;
  readonly depth: number;
};
export type Area = Pick<Box, 'x' | 'y' | 'width' | 'height'>;
export type Shape = 'round' | 'square';
type Opening = 'none' | 'front';

export type Item = Box & {
  readonly name: string;
  readonly shape: Shape;
  /** Whether it shows through the front. */
  readonly opening: Opening;
  /** The part that shows, when the front covers the rest. */
  readonly window?: Area;
  /** `known` comes from the maker, `guess` still has to be measured on the real part. */
  readonly size: 'known' | 'guess';
};

export const CASE = { width: 220, height: 140, wall: 2.5, corner: 8 } as const;
const EDGE = 5;

type Grid = {
  readonly columns: number;
  readonly pitch: number | readonly [x: number, y: number];
  readonly from: readonly [x: number, y: number];
};
const place = ({ columns, pitch, from: [x, y] }: Grid, at: number) => {
  const [across, down] = typeof pitch === 'number' ? [pitch, pitch] : pitch;
  return { x: x + (at % columns) * across, y: y + Math.floor(at / columns) * down };
};

const many = (count: number, make: (at: number) => Item): readonly Item[] =>
  Array.from({ length: count }, (_, at) => make(at));

export const PIXELS = { width: 1280, height: 720 } as const;
/**
 * The size everything on the screen is drawn at, before it is made larger. A smaller one makes all words and
 * buttons larger. This is the only place that says so.
 */
export const PICTURE = { width: 640, height: 360 } as const;
/** The part of the screen that lights up. */
export const PICTURE_BOX: Area = { x: EDGE + 8.29, y: EDGE + 4.21, width: 110.32, height: 62.28 };
/** How far the hole in the front stays away from the picture on each side. */
const AROUND_PICTURE = 0.5;
/** Waveshare 5 inch DSI LCD (D). The front covers its black border. */
export const SCREEN = {
  name: 'Screen',
  x: EDGE,
  y: EDGE,
  z: 0,
  width: 126.9,
  height: 70.7,
  depth: 13.1,
  shape: 'square',
  opening: 'front',
  window: {
    x: PICTURE_BOX.x - AROUND_PICTURE,
    y: PICTURE_BOX.y - AROUND_PICTURE,
    width: PICTURE_BOX.width + 2 * AROUND_PICTURE,
    height: PICTURE_BOX.height + 2 * AROUND_PICTURE,
  },
  size: 'known',
} as const satisfies Item;

const RIGHT = SCREEN.x + SCREEN.width + 5.5;

const PAD_GRID: Grid = { columns: 4, pitch: 15, from: [RIGHT + 10, 38] };
export const PADS = many(16, (at) => ({
  name: `Pad ${String(at + 1)}`,
  ...place(PAD_GRID, at),
  z: 0,
  width: 13,
  height: 13,
  depth: 8,
  shape: 'square',
  opening: 'front',
  size: 'guess',
}));

const BUTTON_NAMES = ['Play', 'Record', 'Click', 'Undo', 'Sounds', 'Octave −', 'Octave +'] as const;
const BUTTON_GRID: Grid = { columns: 3, pitch: [14.5, 10.5], from: [RIGHT, EDGE] };
export const BUTTONS = BUTTON_NAMES.map(
  (name, at): Item => ({
    name,
    ...place(BUTTON_GRID, at),
    z: 0,
    width: 13,
    height: 9,
    depth: 8,
    shape: 'square',
    opening: 'front',
    size: 'guess',
  }),
);

export const ARROW_SIGNS: Readonly<Record<Arrow, string>> = {
  up: '▲',
  left: '◀',
  ok: 'OK',
  right: '▶',
  down: '▼',
};
const ARROW_GRID: Grid = { columns: 3, pitch: 10.5, from: [184, EDGE] };
/** Where up, left, OK, right and down are in a square of nine. */
const CROSS = [1, 3, 4, 5, 7] as const;
export const ARROW_KEYS = ARROWS.map(
  (name, at): Item => ({
    name: ARROW_SIGNS[name],
    ...place(ARROW_GRID, CROSS[at] ?? 0),
    z: 0,
    width: 9.5,
    height: 9.5,
    depth: 8,
    shape: 'square',
    opening: 'front',
    size: 'guess',
  }),
);

const KNOB_NAMES = ['Knob 1', 'Knob 2', 'Knob 3', 'Knob 4', 'Volume'] as const;
export const KNOBS = KNOB_NAMES.map(
  (name, at): Item => ({
    name,
    x: PICTURE_BOX.x + at * 24.1,
    y: 81,
    z: 0,
    width: 14,
    height: 14,
    depth: 10,
    shape: 'round',
    opening: 'front',
    size: 'guess',
  }),
);

const KEY_COUNT = 25;
const KEY_PITCH = (CASE.width - 2 * EDGE) / 15;
const KEY = { width: 12.5, height: 15, depth: 8 } as const;
const BLACK_KEYS: ReadonlySet<number> = new Set([1, 3, 6, 8, 10]);
const isBlack = (at: number) => BLACK_KEYS.has(at % 12);
/** Two rows of small buttons, placed like the keys of a piano. */
export const KEYS = many(KEY_COUNT, (at) => {
  const whites = Array.from({ length: at }, (_, before) => before).filter(
    (before) => !isBlack(before),
  ).length;
  const middle = EDGE + KEY_PITCH * (isBlack(at) ? whites : whites + 0.5);
  return {
    name: `Key ${String(at + 1)}`,
    x: middle - KEY.width / 2,
    y: isBlack(at) ? 101 : 119,
    z: 0,
    ...KEY,
    shape: 'square',
    opening: 'front',
    size: 'guess',
  };
});

export const FRONT: readonly Item[] = [
  SCREEN,
  ...BUTTONS,
  ...ARROW_KEYS,
  ...PADS,
  ...KNOBS,
  ...KEYS,
];

const BEHIND_PADS = 10;
const inside = (name: string, box: Box, size: Item['size'] = 'guess'): Item => ({
  name,
  ...box,
  shape: 'square',
  opening: 'none',
  size,
});
const PI = { x: 156, width: 56.5, y: EDGE, height: 85.6 } as const;

export const INSIDE: readonly Item[] = [
  inside('Battery and its board', { x: 55, y: 8, z: 14, width: 70, height: 60, depth: 14 }),
  inside('Raspberry Pi 4 and audio board', { ...PI, z: BEHIND_PADS, depth: 23 }),
  inside('Room for the USB plug of the Pico', {
    x: 160,
    y: PI.y + PI.height,
    z: BEHIND_PADS,
    width: 48,
    height: 35,
    depth: 17,
  }),
  inside('Pico', { x: 80, y: 106, z: 12, width: 51, height: 21, depth: 5 }, 'known'),
  inside('SD card reader', { x: 2.5, y: 30, z: 16, width: 45, height: 30, depth: 6 }),
  inside('Speaker', { x: 20, y: 104, z: 12, width: 40, height: 28, depth: 10 }),
];

export const ITEMS: readonly Item[] = [...FRONT, ...INSIDE];
