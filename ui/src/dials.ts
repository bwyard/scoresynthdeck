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
};

const VOLUME: Dial = { name: 'Volume', ends: ['Quiet', 'Loud'], choices: [] };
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

export const volumeSlider = (part: Part | undefined) =>
  sliderOf(VOLUME, VOLUME_KNOB, part?.volume ?? 0);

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
