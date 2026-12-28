import { CHOSEN_DECK, CHOSEN_PLAN, type DrawnDeck, type Piece } from './chosen';
import type { Area, Item } from './measurements';
import type { Hole } from './plan';

/**
 * Other places for the fixed buttons, only to try them. Each one is a few changes to the chosen design. When one of
 * them is chosen, it goes into the design, and this file and trying.svelte.ts can go.
 */
type Spot = Partial<Area>;
type Places = Readonly<Record<string, Spot>>;
type Changes = {
  /** Where something is now, by its name. */
  readonly spots: Places;
  /** How far something goes to the right and down. */
  readonly by: Readonly<Record<string, readonly [right: number, down: number]>>;
};

const at = (x: number, y: number, width = 12, height = 12): Area => ({ x, y, width, height });
const { deck, items, soundHoles } = CHOSEN_PLAN;

const allBy = (list: readonly Item[], right: number) =>
  Object.fromEntries(list.map(({ name }) => [name, [right, 0] as const]));

const TIDY: Changes = {
  spots: {
    Play: at(201, 5, 13, 13.5),
    Record: at(201, 20, 13, 13.5),
    Click: at(217, 5),
    Sounds: at(217, 18.5),
    Undo: at(232, 5),
    'Octave +': at(247, 5),
    'Octave −': at(247, 18.5),
  },
  by: allBy(deck.arrows, 10.9),
};
/** The screws and one speaker go out of the way of the octave buttons. */
const BY_HAND: Changes = {
  spots: {
    Undo: at(202, 5),
    Click: at(218.5, 5),
    Sounds: at(232, 5),
    Play: at(273.5, 104, 18, 15),
    Record: at(273.5, 120.5, 18, 15),
    'Octave +': at(3.5, 125, 13, 12),
    'Octave −': at(3.5, 138, 13, 12),
    'Screw 1': { x: 26.7, y: 146 },
    'Screw 2': { x: 26.7, y: 178 },
    'Headphones 1': { x: 36 },
  },
  by: { ...allBy(deck.keys, 9), 'Left speaker': [0, 6] },
};
const FREE = at(202, 20, 14, 14);

const movedTo = (item: Item, { x = item.x, y = item.y, ...size }: Spot): Item => ({
  ...item,
  ...size,
  x,
  y,
  ...(item.window && {
    window: { ...item.window, x: item.window.x + x - item.x, y: item.window.y + y - item.y },
  }),
});
const placed =
  ({ spots, by }: Changes) =>
  (item: Item): Item => {
    const [right, down] = by[item.name] ?? [0, 0];
    return movedTo(item, { x: item.x + right, y: item.y + down, ...spots[item.name] });
  };

const turned = <Any extends Area>(area: Any): Any => ({
  ...area,
  x: deck.width - area.x - area.width,
});
const mirrored = (item: Item): Item => ({
  ...turned(item),
  ...(item.window && { window: turned(item.window) }),
});
const byPlace = (one: Area, other: Area) => one.x - other.x;
const named = (list: readonly Item[], name: string) => list.find((item) => item.name === name);

/** What is counted or read from left to right keeps that order, also when its places are mirrored. */
const IN_ORDER = [deck.arrows, deck.pads, deck.knobs, deck.sliders];
/** What is on the other side of the case. */
const PARTNERS: Readonly<Record<string, string>> = {
  'Left speaker': 'Right speaker',
  'Right speaker': 'Left speaker',
  'Screw 1': 'Screw 4',
  'Screw 2': 'Screw 5',
  'Screw 4': 'Screw 1',
  'Screw 5': 'Screw 2',
};
const TURNED: ReadonlySet<string> = new Set([
  ...[deck.screen, ...deck.buttons].map(({ name }) => name),
  'Microphone',
  'Screw 3',
]);

/** The same places seen in a mirror. The piano, the sockets and what is inside stay where the design has them. */
const mirror = (list: readonly Item[]): readonly Item[] => {
  const inOrder = (item: Item, group: readonly Item[]): Item => {
    const row = group
      .map(({ name }) => named(list, name) ?? item)
      .filter(({ y }) => y === named(list, item.name)?.y)
      .toSorted(byPlace);
    const place = row.findIndex(({ name }) => name === item.name);
    return { ...(row.map(mirrored).toSorted(byPlace)[place] ?? item), name: item.name };
  };
  return items.map((item) => {
    const group = IN_ORDER.find((one) => one.includes(item));
    if (group) return inOrder(item, group);
    const source = PARTNERS[item.name] ?? (TURNED.has(item.name) ? item.name : undefined);
    const other = source === undefined ? undefined : named(list, source);
    return other ? { ...mirrored(other), name: item.name } : item;
  });
};

const isOver = ({ x, y, width, height }: Area, hole: Hole) =>
  hole.x >= x && hole.x <= x + width && hole.y >= y && hole.y <= y + height;

/** The front of the deck, when everything is at these places. Tab goes through `buttons` in this order. */
const drawnAt = (list: readonly Item[], buttons: readonly string[]): DrawnDeck => {
  const now = (item: Item) => named(list, item.name) ?? item;
  const right = now(deck.screen).x - deck.screen.x;
  const beside = <Any extends Area>(area: Any): Any => ({ ...area, x: area.x + right });
  const holeAt = (hole: Hole): Hole => {
    const part = CHOSEN_PLAN.parts.find(
      (one) => /speaker|Microphone/.test(one.name) && isOver(one, hole),
    );
    const [from, to] = [part ?? { x: 0, y: 0 }, part ? now(part) : { x: 0, y: 0 }];
    return { ...hole, x: hole.x + to.x - from.x, y: hole.y + to.y - from.y };
  };
  return {
    ...CHOSEN_DECK,
    picture: beside(deck.picture),
    glass: beside(deck.glass),
    screen: now(deck.screen),
    buttons: buttons.flatMap((name) => named(list, name) ?? []),
    arrows: deck.arrows.map(now),
    pads: deck.pads.map(now),
    knobs: deck.knobs.map(now),
    sliders: deck.sliders.map(now),
    keys: deck.keys.map(now),
    front: deck.front.map(now),
    soundHoles: soundHoles.map(holeAt),
  };
};

const MIRRORED_ORDER: readonly Piece[] = [
  'arrows',
  'buttons',
  'pads',
  'sliders',
  'lower',
  'screen',
  'knobs',
  'keys',
];

type Layout = {
  readonly id: 'now' | 'a' | 'b' | 'c';
  readonly title: string;
  /** What is different, in one line. */
  readonly words: string;
  /** Everything outside and inside the case, to check that it fits. */
  readonly items: readonly Item[];
  readonly deck: DrawnDeck;
};
export type LayoutId = Layout['id'];

const OCTAVES = ['Octave +', 'Octave −'] as const;
const tidy = items.map(placed(TIDY));
const byHand = items.map(placed(BY_HAND));
const forLeftHand = mirror(byHand);
export const LAYOUTS: readonly Layout[] = [
  { id: 'now', title: 'Now', words: 'As it is planned today.', items, deck: CHOSEN_DECK },
  {
    id: 'a',
    title: 'A',
    words: 'Tidy. Play and Record are larger, and Octave + is above Octave −.',
    items: tidy,
    deck: drawnAt(tidy, ['Play', 'Record', 'Click', 'Sounds', 'Undo', ...OCTAVES]),
  },
  {
    id: 'b',
    title: 'B',
    words: 'By hand. Large Play and Record are beside the sliders, the octaves beside the piano.',
    items: byHand,
    deck: {
      ...drawnAt(byHand, ['Undo', 'Click', 'Sounds', 'Play', 'Record', ...OCTAVES]),
      free: FREE,
    },
  },
  {
    id: 'c',
    title: 'C',
    words: 'Mirrored, for the left hand. The pads and sliders are on the left.',
    items: forLeftHand,
    deck: {
      ...drawnAt(forLeftHand, ['Sounds', 'Click', 'Undo', 'Play', 'Record', ...OCTAVES]),
      order: MIRRORED_ORDER,
      knobsFrom: 1,
      free: turned(FREE),
    },
  },
];
