/** All sizes are in millimetres. `x` and `y` begin at the top left of the front, `z` at the front. */
export type Box = {
  readonly x: number;
  readonly y: number;
  readonly z: number;
  readonly width: number;
  readonly height: number;
  readonly depth: number;
};
export type Shape = 'round' | 'square';
type Opening = 'none' | 'front';

export type Item = Box & {
  readonly name: string;
  readonly shape: Shape;
  /** Whether it shows through the front. */
  readonly opening: Opening;
  /** `known` comes from the maker, `guess` still has to be measured on the real part. */
  readonly size: 'known' | 'guess';
};

export const CASE = { width: 220, height: 160, wall: 2.5, corner: 8 } as const;
const EDGE = 5;

type Grid = {
  readonly columns: number;
  readonly pitch: number;
  readonly from: readonly [x: number, y: number];
};
const place = ({ columns, pitch, from: [x, y] }: Grid, at: number) => ({
  x: x + (at % columns) * pitch,
  y: y + Math.floor(at / columns) * pitch,
});

const many = (count: number, make: (at: number) => Item): readonly Item[] =>
  Array.from({ length: count }, (_, at) => make(at));

/** 5 inch Touch Display 2, lying on its side. */
export const SCREEN: Item = {
  name: 'Screen',
  x: EDGE,
  y: EDGE,
  z: 0,
  width: 143.5,
  height: 91.5,
  depth: 16,
  shape: 'square',
  opening: 'front',
  size: 'known',
};
const PICTURE = { width: 110.5, height: 62 } as const;
/** The part of the screen that lights up, if it is in the middle. */
export const PICTURE_BOX = {
  x: SCREEN.x + (SCREEN.width - PICTURE.width) / 2,
  y: SCREEN.y + (SCREEN.height - PICTURE.height) / 2,
  ...PICTURE,
} as const;

const RIGHT = SCREEN.x + SCREEN.width + 6.5;

const PAD_GRID: Grid = { columns: 4, pitch: 15, from: [RIGHT, 37] };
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
const BUTTON_GRID: Grid = { columns: 4, pitch: 15, from: [RIGHT, EDGE + 1] };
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

const KNOB_NAMES = ['Knob 1', 'Knob 2', 'Knob 3', 'Knob 4', 'Volume'] as const;
export const KNOBS = KNOB_NAMES.map(
  (name, at): Item => ({
    name,
    x: PICTURE_BOX.x + at * 24.1,
    y: 101,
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
    y: isBlack(at) ? 121 : 139,
    z: 0,
    ...KEY,
    shape: 'square',
    opening: 'front',
    size: 'guess',
  };
});

export const FRONT: readonly Item[] = [SCREEN, ...BUTTONS, ...PADS, ...KNOBS, ...KEYS];

const BEHIND_PADS = 10;
const inside = (name: string, box: Box, size: Item['size'] = 'guess'): Item => ({
  name,
  ...box,
  shape: 'square',
  opening: 'none',
  size,
});
const PI = { x: 156, width: 56.5, y: EDGE, height: 85.6 } as const;
const BATTERY_DEPTH = 12;
const PI_FRONT = BEHIND_PADS + BATTERY_DEPTH;

export const INSIDE: readonly Item[] = [
  inside('Battery and its board', { ...PI, z: BEHIND_PADS, depth: BATTERY_DEPTH }),
  inside('Raspberry Pi 4 and audio board', { ...PI, z: PI_FRONT, depth: 23 }),
  inside('Room for the USB plug of the Pico', {
    x: 160,
    y: PI.y + PI.height,
    z: PI_FRONT,
    width: 48,
    height: 35,
    depth: 17,
  }),
  inside('Pico', { x: 80, y: 126, z: 12, width: 51, height: 21, depth: 5 }, 'known'),
  inside('SD card reader', { x: 2.5, y: 40, z: 18, width: 45, height: 30, depth: 6 }),
  inside('Speaker', { x: 20, y: 122, z: 12, width: 40, height: 28, depth: 10 }),
];

export const ITEMS: readonly Item[] = [...FRONT, ...INSIDE];
