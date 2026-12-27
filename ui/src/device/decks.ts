import {
  type Area,
  ARROW_KEYS,
  BUTTONS,
  CASE,
  DRAWN_WIDTH,
  type Item,
  KEYS,
  KNOBS,
  PADS,
  PICTURE_BOX,
  SCREEN,
} from './measurements';

/** A screen that can be bought. All sizes are in millimetres. */
type Panel = {
  readonly inches: number;
  readonly name: string;
  /** All of the part, with the black border that never lights up. */
  readonly width: number;
  readonly height: number;
  readonly depth: number;
  readonly pixels: readonly [width: number, height: number];
  /** What lights up, counted from the corner of the part. */
  readonly lit: Area;
};

/** What lights up, when only its size is known. Then it is taken to be in the middle. */
const inTheMiddle = (whole: readonly [number, number], lit: readonly [number, number]): Area => ({
  x: (whole[0] - lit[0]) / 2,
  y: (whole[1] - lit[1]) / 2,
  width: lit[0],
  height: lit[1],
});

const SMALL: Panel = {
  inches: 5,
  name: 'Waveshare 5inch DSI LCD (D)',
  width: SCREEN.width,
  height: SCREEN.height,
  depth: SCREEN.depth,
  pixels: [1280, 720],
  lit: { ...PICTURE_BOX, x: PICTURE_BOX.x - SCREEN.x, y: PICTURE_BOX.y - SCREEN.y },
};
/** The one that is planned. Its plan is in plan.ts. */
const LARGE: Panel = {
  inches: 8,
  name: 'Waveshare 8inch DSI LCD (C)',
  width: 194,
  height: 119,
  depth: 8,
  pixels: [1280, 800],
  lit: inTheMiddle([194, 119], [172.82, 108.24]),
};
/** Where the sizes come from, and which of them are not certain, is in docs/hardware.md. */
export const PANELS: readonly Panel[] = [
  SMALL,
  {
    inches: 7,
    name: 'Raspberry Pi Touch Display 2',
    width: 189.32,
    height: 120.24,
    depth: 15,
    pixels: [1280, 720],
    lit: inTheMiddle([189.32, 120.24], [154.56, 86.94]),
  },
  LARGE,
];

/** How far the hole in the front stays away from what lights up. */
const AROUND = PICTURE_BOX.x - SCREEN.window.x;

const moved =
  (right: number, down: number) =>
  (item: Item): Item => ({ ...item, x: item.x + right, y: item.y + down });

/**
 * The deck with this screen. Everything keeps its own size and its order. The case grows by as much as the
 * screen does, the piano stays in the middle, and every knob stays under its words.
 */
const deckWith = (panel: Panel) => {
  const right = panel.width - SMALL.width;
  const down = panel.height - SMALL.height;
  const picture = { ...panel.lit, x: SCREEN.x + panel.lit.x, y: SCREEN.y + panel.lit.y };
  const glass = {
    x: picture.x - AROUND,
    y: picture.y - AROUND,
    width: picture.width + 2 * AROUND,
    height: picture.height + 2 * AROUND,
  };
  const screen: Item = {
    ...SCREEN,
    width: panel.width,
    height: panel.height,
    depth: panel.depth,
    window: glass,
  };
  const beside = moved(right, 0);
  const below = moved(right / 2, down);
  const underItsWords = (knob: Item): Item => {
    const middle = (knob.x + knob.width / 2 - PICTURE_BOX.x) / PICTURE_BOX.width;
    return {
      ...knob,
      x: picture.x + middle * picture.width - knob.width / 2,
      y: knob.y + down,
    };
  };
  const buttons = BUTTONS.map(beside);
  const arrows = ARROW_KEYS.map(beside);
  const pads = PADS.map(beside);
  const knobs = KNOBS.map(underItsWords);
  const keys = KEYS.map(below);
  const [across, up] = panel.pixels;
  return {
    panel,
    width: CASE.width + right,
    height: CASE.height + down,
    corner: CASE.corner,
    /** What lights up, on the front. */
    picture,
    /** How large everything on the screen is drawn. It has the shape of the screen, so all of it is used. */
    drawn: { width: DRAWN_WIDTH, height: (DRAWN_WIDTH * up) / across },
    /** The hole in the front. */
    glass,
    /** All of the screen, also what the front covers. */
    screen,
    buttons,
    arrows,
    pads,
    knobs,
    keys,
    /** Everything that shows. */
    front: [screen, ...buttons, ...arrows, ...pads, ...knobs, ...keys],
  };
};

type Controls = ReturnType<typeof deckWith>;
/** A slider moves in its slot. The rest of it is hidden behind the front. */
export type DeckSize = Controls & { readonly sliders: readonly Item[] };

/** How far a slider moves. The sizes of its body come from its maker, Bourns (PTA3043 and PTA4543). */
const SHORT = { travel: 30, body: 45 } as const;
const LONG = { travel: 45, body: 60 } as const;
const SLOT = { width: 3, more: 3 } as const;
type Way = 'up' | 'across';
const slider = (
  name: string,
  way: Way,
  size: typeof SHORT | typeof LONG,
  at: readonly [number, number],
): Item => {
  const [x, y] = at;
  const wide = 9;
  const long = size.travel + SLOT.more;
  const [before, beside] = [(size.body - long) / 2, (wide - SLOT.width) / 2];
  const isUp = way === 'up';
  return {
    name,
    x,
    y,
    z: 0,
    width: isUp ? wide : size.body,
    height: isUp ? size.body : wide,
    depth: 9,
    shape: 'square',
    opening: 'front',
    window: isUp
      ? { x: x + beside, y: y + before, width: SLOT.width, height: long }
      : { x: x + before, y: y + beside, width: long, height: SLOT.width },
    size: 'known',
  };
};
/**
 * Like the mixer between two record players. Each group has its own volume, `Fade` goes from one to the other. The one for the volume is there instead of the last knob.
 */
const SLIDERS: readonly Item[] = [
  slider('Fade', 'across', LONG, [152, 131.5]),
  slider('Group 1', 'up', SHORT, [221, 100]),
  slider('Group 2', 'up', SHORT, [239, 100]),
  slider('Volume', 'up', SHORT, [257, 100]),
];
const withSliders = (deck: Controls, sliders: readonly Item[]): DeckSize => {
  const knobs = sliders.length ? deck.knobs.slice(0, -1) : deck.knobs;
  const front = deck.front.filter((item) => !deck.knobs.includes(item) || knobs.includes(item));
  return { ...deck, knobs, sliders, front: [...front, ...sliders] };
};

/** Only the planned one has room for sliders. */
export const DECKS: readonly DeckSize[] = PANELS.map((panel) =>
  withSliders(deckWith(panel), panel === LARGE ? SLIDERS : []),
);
/** The size that is planned. The others are to compare. */
export const PLANNED = LARGE.inches;
export const PLANNED_DECK = withSliders(deckWith(LARGE), SLIDERS);
/** Where it is in the list. */
export const PLANNED_AT = PANELS.indexOf(LARGE);

const largest = (size: (deck: DeckSize) => number) => Math.max(...DECKS.map(size));
/** Room for every one of them, so that all can be drawn at one scale. */
export const ROOM = {
  width: largest(({ width }) => width),
  height: largest(({ height }) => height),
} as const;
