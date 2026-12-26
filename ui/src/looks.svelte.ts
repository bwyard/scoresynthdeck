import type { Store } from './buttons.svelte';

type Choice<Value> = { readonly name: string; readonly value: Value };

/** What is lit, and what a knob says. Black words can be read on all of them. */
export const COLOURS: readonly Choice<string>[] = [
  { name: 'Orange', value: '#ff9d5c' },
  { name: 'Yellow', value: '#f2d35e' },
  { name: 'Green', value: '#7fe0a3' },
  { name: 'Blue', value: '#7fbcff' },
  { name: 'Purple', value: '#c3a5ff' },
  { name: 'Pink', value: '#ff9ecb' },
];

type Ground = {
  readonly page: string;
  readonly ground: string;
  readonly case: string;
  readonly button: string;
};
/** What is behind everything. White words can be read on all of them. */
export const GROUNDS: readonly Choice<Ground>[] = [
  {
    name: 'Grey',
    value: { page: '#17151b', ground: '#1d1b22', case: '#322e39', button: '#46414f' },
  },
  {
    name: 'Black',
    value: { page: '#000000', ground: '#000000', case: '#0e0e10', button: '#2c2c31' },
  },
  {
    name: 'Night blue',
    value: { page: '#0b1220', ground: '#101a2c', case: '#1c2a44', button: '#324667' },
  },
  {
    name: 'Forest',
    value: { page: '#0d1712', ground: '#12201a', case: '#1f332a', button: '#365244' },
  },
  {
    name: 'Plum',
    value: { page: '#190f1c', ground: '#221526', case: '#39233f', button: '#593a61' },
  },
];

/** How much larger the window draws everything. It never gets larger than the window. */
export const SIZES: readonly Choice<number>[] = [
  { name: 'Small', value: 0.8 },
  { name: 'Normal', value: 1 },
  { name: 'Large', value: 1.25 },
  { name: 'As large as fits', value: 4 },
];

const FIRST = { colour: 'Orange', ground: 'Grey', size: 'Normal' } as const;
type Kept = Readonly<Record<keyof typeof FIRST, string>>;
const LISTS = { colour: COLOURS, ground: GROUNDS, size: SIZES } as const;
const isWhat = (what: string): what is keyof Kept => Object.hasOwn(FIRST, what);

const KEY = 'looks';
/** What was kept, without anything that is unknown or damaged. */
const read = (text: string | null): Kept => {
  try {
    const kept: unknown = JSON.parse(text ?? '{}');
    const good = Object.entries(kept ?? {}).filter(
      ([what, name]) => isWhat(what) && LISTS[what].some((choice) => choice.name === name),
    );
    return { ...FIRST, ...Object.fromEntries(good) };
  } catch {
    return FIRST;
  }
};
const valueOf = <Value>(choices: readonly Choice<Value>[], name: string): Value | undefined =>
  choices.find((choice) => choice.name === name)?.value;

/** The colours and the size of everything. They are kept in `store`. */
export const createLooks = (store: Store) => {
  let kept = $state.raw<Kept>(read(store.getItem(KEY)));
  const change = (next: Kept) => {
    kept = next;
    store.setItem(KEY, JSON.stringify(next));
  };
  return {
    get colour() {
      return kept.colour;
    },
    get ground() {
      return kept.ground;
    },
    get size() {
      return kept.size;
    },
    get zoom() {
      return valueOf(SIZES, kept.size) ?? 1;
    },
    /** The colours as app.css calls them. */
    get colours(): Readonly<Record<string, string>> {
      const ground = valueOf(GROUNDS, kept.ground);
      return {
        '--accent': valueOf(COLOURS, kept.colour) ?? '',
        '--page': ground?.page ?? '',
        '--ground': ground?.ground ?? '',
        '--case': ground?.case ?? '',
        '--button': ground?.button ?? '',
      };
    },
    choose: (what: keyof Kept, name: string) => {
      change({ ...kept, [what]: name });
    },
    reset: () => {
      change(FIRST);
    },
  };
};

export type Looks = ReturnType<typeof createLooks>;
