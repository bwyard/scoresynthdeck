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
  /** How wide everything on it is drawn. */
  readonly drawn: number;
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
  drawn: DRAWN_WIDTH.small,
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
  drawn: DRAWN_WIDTH.planned,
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
    drawn: DRAWN_WIDTH.small,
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
    drawn: { width: panel.drawn, height: (panel.drawn * up) / across },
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
export type DeckSize = Controls & {
  readonly sliders: readonly Item[];
  /** Goes through a list, and is pressed for OK. */
  readonly scroll?: Item;
  /** Where the microphone is, when it is not at its usual place. */
  readonly microphone?: Pick<Area, 'x' | 'y'>;
};

/** How far a slider moves. The sizes of its body come from its maker, Bourns (PTA2043, PTA3043 and PTA4543). */
const SHORTEST = { travel: 20, body: 35 } as const;
const SHORT = { travel: 30, body: 45 } as const;
const LONG = { travel: 45, body: 60 } as const;
const SLOT = { width: 3, more: 3 } as const;
/** What somebody holds of it: along its way, and across. The slot is less wide. */
export const CAP = { long: 7, wide: 13 } as const;
type Way = 'up' | 'across';
const slider = (
  name: string,
  way: Way,
  size: { readonly travel: number; readonly body: number },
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
 * Like the mixer between two record players. Each group has its own volume, `Crossfader` goes from one to the other. The one for the volume is there instead of the last knob.
 */
const FADE = slider('Crossfader', 'across', LONG, [152, 131.5]);
const uprights = (size: typeof SHORT | typeof SHORTEST, y: number) =>
  (
    [
      ['Group 1', 218],
      ['Group 2', 236],
      ['Volume', 254],
    ] as const
  ).map(([name, x]) => slider(name, 'up', size, [x, y]));
const SLIDERS: readonly Item[] = [FADE, ...uprights(SHORT, 104)];
/** With less travel, so that the pads above them have more room. */
export const SHORTER_SLIDERS: readonly Item[] = [FADE, ...uprights(SHORTEST, 114)];
/** All the room its cap comes to. */
export const reachOf = (item: Item): Area => {
  const slot = item.window ?? item;
  const isUp = slot.height > slot.width;
  const long = Math.max(slot.width, slot.height) - SLOT.more + CAP.long;
  const [width, height] = isUp ? [CAP.wide, long] : [long, CAP.wide];
  return {
    x: slot.x + (slot.width - width) / 2,
    y: slot.y + (slot.height - height) / 2,
    width,
    height,
  };
};
/** Pads and white keys that are easier to hit. The 8 inch deck has room for them. */
const LARGER = {
  pad: 14.5,
  padPitch: 16,
  white: { width: 14, height: 17 },
  spread: 15.5 / 14,
  gap: 1.5,
} as const;
/**
 * The black keys fill their row, as the white ones do: two of them above the first three white keys of an octave,
 * three above the other four.
 */
const BLACK_ROW = [
  { from: 0, over: 3, among: 2, place: 0 },
  { from: 0, over: 3, among: 2, place: 1 },
  { from: 3, over: 4, among: 3, place: 0 },
  { from: 3, over: 4, among: 3, place: 1 },
  { from: 3, over: 4, among: 3, place: 2 },
] as const;
const withLargerKeys = (deck: Controls): Controls => {
  const { pad, padPitch, white, spread, gap } = LARGER;
  const middleOf = ({ x, width }: Item) => x + width / 2;
  const [first] = deck.pads;
  const [top, across] = [(first?.y ?? 0) - 1, deck.pads.slice(0, 4).map(middleOf)];
  const padsAt = (Math.min(...across) + Math.max(...across)) / 2 - (3 * padPitch + pad) / 2;
  const pads = deck.pads.map((item, at) => ({
    ...item,
    x: padsAt + (at % 4) * padPitch,
    y: top + Math.floor(at / 4) * padPitch,
    width: pad,
    height: pad,
  }));
  const lowest = Math.max(...deck.keys.map(({ y }) => y));
  const spreadOut = (item: Item) => deck.width / 2 + (middleOf(item) - deck.width / 2) * spread;
  const whites = deck.keys.filter(({ y }) => y === lowest).map(spreadOut);
  const pitch = (whites[1] ?? 0) - (whites[0] ?? 0);
  const start = (whites[0] ?? 0) - pitch / 2;
  const blackKey = (item: Item, at: number): Item => {
    const { from, over, among, place } = BLACK_ROW[at % BLACK_ROW.length] ?? {
      from: 0,
      over: 1,
      among: 1,
      place: 0,
    };
    const octave = Math.floor(at / BLACK_ROW.length) * 7;
    const share = (over * pitch) / among;
    return {
      ...item,
      x: start + (octave + from) * pitch + place * share + gap / 2,
      width: share - gap,
    };
  };
  const blacks = deck.keys.filter(({ y }) => y !== lowest).map(blackKey);
  const keys = deck.keys.map(
    (item): Item =>
      blacks.find(({ name }) => name === item.name) ?? {
        ...item,
        ...white,
        x: spreadOut(item) - white.width / 2,
      },
  );
  const { screen, buttons, arrows, knobs } = deck;
  return {
    ...deck,
    pads,
    keys,
    front: [screen, ...buttons, ...arrows, ...pads, ...knobs, ...keys],
  };
};
const withSliders = (deck: Controls, sliders: readonly Item[]): DeckSize => {
  const knobs = sliders.length ? deck.knobs.slice(0, -1) : deck.knobs;
  const front = deck.front.filter((item) => !deck.knobs.includes(item) || knobs.includes(item));
  return { ...deck, knobs, sliders, front: [...front, ...sliders] };
};

export const PLANNED_DECK = withSliders(withLargerKeys(deckWith(LARGE)), SLIDERS);
/** Only the planned one has room for sliders and for larger pads and keys. */
export const DECKS: readonly DeckSize[] = PANELS.map((panel) =>
  panel === LARGE ? PLANNED_DECK : withSliders(deckWith(panel), []),
);
/** The size that is planned. The others are to compare. */
export const PLANNED = LARGE.inches;
/** Where it is in the list. */
export const PLANNED_AT = PANELS.indexOf(LARGE);

/** Room for every one of these, so that all can be drawn at one scale. */
export const roomFor = (decks: readonly Pick<Area, 'width' | 'height'>[]) => ({
  width: Math.max(...decks.map(({ width }) => width)),
  height: Math.max(...decks.map(({ height }) => height)),
});
