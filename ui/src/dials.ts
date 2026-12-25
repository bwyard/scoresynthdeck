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

const wordDial = (words: readonly string[]): Dial => ({
  name: 'Word',
  ends: ['', ''],
  choices: words.map((name, at) => ({ name, from: at / words.length, words: [] })),
});

const textAt = ({ choices }: Dial, value: number) =>
  choices[chosenAt(choices, value)]?.name ?? String(Math.round(value * 100));

/** What every knob of a sound does now. Knobs that do nothing are left out. */
export const slidersOf = (sound: Sound | undefined, part: Part | undefined): readonly Slider[] => {
  const values = knobValues(part);
  const dials = sound?.dials ?? [];
  const first = dials[0]?.choices ?? [];
  const words = first[chosenAt(first, values[0] ?? 0)]?.words ?? [];
  const slider = (dial: Dial, knob: number): Slider => {
    const value = values[knob] ?? 0;
    return { ...dial, knob, value, text: textAt(dial, value) };
  };
  return [
    ...dials.map((dial, knob) =>
      slider(knob === WORD_KNOB && words.length > 0 ? wordDial(words) : dial, knob),
    ),
    slider(VOLUME, VOLUME_KNOB),
  ];
};
