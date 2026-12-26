import {
  type Area,
  ARROW_KEYS,
  BUTTONS,
  CASE,
  type Item,
  KEYS,
  KNOBS,
  PADS,
  PICTURE,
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
  lit: { ...PICTURE_BOX, x: PICTURE_BOX.x - SCREEN.x, y: PICTURE_BOX.y - SCREEN.y },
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
    lit: inTheMiddle([189.32, 120.24], [154.56, 86.94]),
  },
  {
    inches: 8,
    name: 'Waveshare 8inch DSI LCD (C)',
    width: 194,
    height: 119,
    depth: 13,
    lit: inTheMiddle([194, 119], [172.82, 108.24]),
  },
];

/** How far the hole in the front stays away from what lights up. */
const AROUND = PICTURE_BOX.x - SCREEN.window.x;

const moved =
  (right: number, down: number) =>
  (item: Item): Item => ({ ...item, x: item.x + right, y: item.y + down });

/** The largest picture of the usual shape in what lights up. A screen of another shape keeps black bars. */
const pictureIn = ({ x, y, width, height }: Area): Area => {
  const size = Math.min(width / PICTURE.width, height / PICTURE.height);
  const [wide, high] = [PICTURE.width * size, PICTURE.height * size];
  return { x: x + (width - wide) / 2, y: y + (height - high) / 2, width: wide, height: high };
};

/**
 * The deck with this screen. Everything keeps its own size and its order. The case grows by as much as the
 * screen does, the piano stays in the middle, and every knob stays under its words.
 */
const deckWith = (panel: Panel) => {
  const right = panel.width - SMALL.width;
  const down = panel.height - SMALL.height;
  const lit = { ...panel.lit, x: SCREEN.x + panel.lit.x, y: SCREEN.y + panel.lit.y };
  const picture = panel === SMALL ? PICTURE_BOX : pictureIn(lit);
  const beside = moved(right, 0);
  const underItsWords = (knob: Item): Item => {
    const middle = (knob.x + knob.width / 2 - PICTURE_BOX.x) / PICTURE_BOX.width;
    return {
      ...knob,
      x: picture.x + middle * picture.width - knob.width / 2,
      y: knob.y + down,
    };
  };
  return {
    panel,
    width: CASE.width + right,
    height: CASE.height + down,
    corner: CASE.corner,
    picture,
    /** The screen is taller than the picture, so it stays black above and below. */
    hasBars: lit.height - picture.height > 1,
    glass: {
      x: lit.x - AROUND,
      y: lit.y - AROUND,
      width: lit.width + 2 * AROUND,
      height: lit.height + 2 * AROUND,
    },
    /** All of the screen, also what the front covers. */
    screen: { ...SCREEN, width: panel.width, height: panel.height, depth: panel.depth },
    buttons: BUTTONS.map(beside),
    arrows: ARROW_KEYS.map(beside),
    pads: PADS.map(beside),
    knobs: KNOBS.map(underItsWords),
    keys: KEYS.map(moved(right / 2, down)),
  };
};

export type DeckSize = ReturnType<typeof deckWith>;
export const DECKS: readonly DeckSize[] = PANELS.map(deckWith);

const largest = (size: (deck: DeckSize) => number) => Math.max(...DECKS.map(size));
/** Room for every one of them, so that all can be drawn at one scale. */
export const ROOM = {
  width: largest(({ width }) => width),
  height: largest(({ height }) => height),
} as const;
