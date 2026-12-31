import { inRange } from './notes';
import { knobValues, VOLUME_KNOB } from './parts';
import type { Choice } from './types/Choice';
import type { Dial } from './types/Dial';
import type { Part } from './types/Part';
import type { Sound } from './types/Sound';

export type Slider = Pick<Dial, 'name' | 'ends' | 'choices'> & {
  readonly knob: number;
  readonly value: number;
  /** Where it is now, in words. */
  readonly text: string;
  /** What its number goes up to, when that is not 100. */
  readonly most?: number;
  /** How many there are behind each choice. */
  readonly counts?: readonly (number | undefined)[];
  /** Set when the first choice is what plays now, and not one of this list. */
  readonly isElsewhere?: boolean;
  /** Set when what it says is clear without its name, which the narrow row on the deck leaves out. */
  readonly isPlainAlone?: boolean;
};

/** Not called a volume, because that is the slider for everything. */
const LOUDNESS: Dial = { name: 'This sound', ends: ['Quiet', 'Loud'], choices: [] };
/** What a knob is called that goes through sounds. */
export const SOUND = 'Sound';
/** The knob that picks a word, while the first one picks a list of words. */
const WORD_KNOB = 2;

/** Which choice a dial is at. The last one that begins before it. */
export const chosenAt = (choices: readonly Choice[], value: number) =>
  Math.max(
    choices.findLastIndex(({ from }) => from <= value),
    0,
  );

/** The middle of a choice, so that it is far from its neighbours. */
export const middleOf = (choices: readonly Choice[], at: number) =>
  ((choices[at]?.from ?? 0) + (choices[at + 1]?.from ?? 1)) / 2;

const byName = new Intl.Collator('en', { numeric: true });

/** A list to pick from by name. Sounds go from A to Z; other lists have an order that says something. */
export const optionsOf = ({ name, choices, counts, isElsewhere }: Slider) => {
  const all = choices.map((choice, at) => {
    const count = counts?.[at];
    return { at, name: count === undefined ? choice.name : `${choice.name} (${String(count)})` };
  });
  const own = all.slice(isElsewhere ? 1 : 0);
  const sorted = name === SOUND ? own.toSorted((a, b) => byName.compare(a.name, b.name)) : own;
  return { options: isElsewhere ? [...all.slice(0, 1), ...sorted] : sorted, count: own.length };
};

const listDial = (name: string, names: readonly string[]): Dial => ({
  name,
  ends: ['', ''],
  choices: names.map((choice, at) => ({ name: choice, from: at / names.length, words: [] })),
});

const textAt = ({ choices }: Dial, value: number) =>
  choices[chosenAt(choices, value)]?.name ?? String(Math.round(value * 100));

export const sliderOf = (dial: Dial, knob: number, value: number): Slider => ({
  ...dial,
  knob,
  value,
  text: textAt(dial, value),
});

/** A knob that goes through a list of names, one by one. */
export const listSlider = (
  { name, knob }: Pick<Slider, 'name' | 'knob'>,
  names: readonly string[],
  at: number,
) => {
  const dial = listDial(name, names);
  return sliderOf(dial, knob, middleOf(dial.choices, at));
};

/** One thing to choose from a list, which a knob can do too. */
export type Listed = {
  readonly name: string;
  readonly choices: readonly string[];
  readonly at: number;
  readonly choose: (at: number) => unknown;
};

/** Gives the first knobs a list each. */
export const listKnobs = (lists: () => readonly Listed[]) => {
  const sliderFor = ({ name, choices, at }: Listed, knob: number) =>
    listSlider({ name, knob }, choices, at);
  const goTo = async (knob: number, next: (slider: Slider) => number) => {
    const list = lists()[knob];
    if (!list) return;
    const at = inRange(next(sliderFor(list, knob)), 0, list.choices.length - 1);
    if (at !== list.at) await list.choose(at);
  };
  return {
    get dials() {
      return lists().map(sliderFor);
    },
    turnBy: (knob: number, clicks: number) =>
      goTo(knob, ({ choices, value }) => chosenAt(choices, value) + clicks),
    turnTo: (knob: number, value: number) => goTo(knob, ({ choices }) => chosenAt(choices, value)),
  };
};

/** How loud the chosen sound is, next to the others. */
export const volumeSlider = (part: Part | undefined) =>
  sliderOf(LOUDNESS, VOLUME_KNOB, part?.volume ?? 0);

/**
 * What each knob of a deck does. Where the slider for everything took the place of the last knob, the one before
 * it has the volume of the chosen sound, on every page where it does nothing else.
 */
export const dialsOf = (dials: readonly Slider[], knobs: number) => {
  const on = (at: number) => dials.find(({ knob }) => knob === at);
  return Array.from({ length: knobs }, (_, at) =>
    knobs === VOLUME_KNOB && at === knobs - 1 ? (on(at) ?? on(VOLUME_KNOB)) : on(at),
  );
};

/** What every knob of a sound does now. Knobs that do nothing are left out. */
export const slidersOf = (sound: Sound | undefined, part: Part | undefined): readonly Slider[] => {
  const values = knobValues(part);
  const dials = sound?.dials ?? [];
  const first = dials[0]?.choices ?? [];
  const words = first[chosenAt(first, values[0] ?? 0)]?.words ?? [];
  return [
    ...dials.map((dial, knob) =>
      sliderOf(
        knob === WORD_KNOB && words.length > 0 ? listDial('Word', words) : dial,
        knob,
        values[knob] ?? 0,
      ),
    ),
    volumeSlider(part),
  ];
};

type InList = { readonly names: readonly string[]; readonly at: number; readonly text: string };
/** A knob that goes through a list. What is not in it goes in front, with its own `text`. */
export const listedSlider = (
  dial: Pick<Slider, 'name' | 'knob'>,
  { names, at, text }: InList,
): Slider =>
  at < 0
    ? { ...listSlider(dial, [text, ...names], 0), isElsewhere: true }
    : listSlider(dial, names, at);
/** Which one of the list itself this place is. Below 0 it is what goes in front. */
export const ownAt = ({ isElsewhere }: Slider, at: number) => (isElsewhere ? at - 1 : at);
