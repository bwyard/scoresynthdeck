import { chosenAt, listSlider, type Slider, sliderOf } from './dials';
import type { ListedNote } from './listing';
import { lengthText, loudnessText } from './listing-text';
import { inRange, noteName } from './notes';

const NOTES = 128;
const PERCENT_A_CLICK = 5;
const SHORTEST = 0.5;

export type Turned = 'note' | 'loudness' | 'length';

const lengthsUpTo = (steps: number) => [
  SHORTEST,
  ...Array.from({ length: steps }, (_, at) => at + 1),
];
export const nextIn = (all: readonly number[], now: number, clicks: number) => {
  const at =
    clicks > 0 ? all.findLastIndex((one) => one <= now) : all.findIndex((one) => one >= now);
  const from = at < 0 && clicks < 0 ? all.length : at;
  return all[inRange(from + clicks, 0, all.length - 1)] ?? now;
};
const louder = (loudness: number, clicks: number) => {
  const now = (loudness * 100) / PERCENT_A_CLICK;
  const from = clicks > 0 ? Math.floor(now + 1e-3) : Math.ceil(now - 1e-3);
  return inRange((from + clicks) * PERCENT_A_CLICK, PERCENT_A_CLICK, 100) / 100;
};

export const turnedBy = (played: ListedNote, what: Turned, clicks: number, steps: number) => {
  const now = played[what];
  if (now === undefined) return undefined;
  if (what === 'note') return inRange(now + clicks, 0, NOTES - 1);
  return what === 'loudness' ? louder(now, clicks) : nextIn(lengthsUpTo(steps), now, clicks);
};

const noteNames = Array.from({ length: NOTES }, (_, note) => noteName(note));
export const TURNS: readonly Turned[] = ['note', 'loudness', 'length'];

const lengthSlider = (knob: number, length: number, steps: number) => {
  const all = lengthsUpTo(steps);
  return listedSlider(
    { name: 'Length', knob },
    { names: all.map(String), at: all.indexOf(length), text: lengthText(length) },
  );
};

export const noteSliders = (
  { note, loudness, length }: ListedNote,
  from: number,
  steps: number,
): readonly Slider[] => [
  listSlider({ name: 'Note', knob: from }, noteNames, note),
  ...(loudness === undefined
    ? []
    : [
        {
          ...sliderOf(
            { name: 'Loudness', ends: ['Soft', 'Loud'], choices: [] },
            from + 1,
            loudness,
          ),
          text: loudnessText(loudness),
        },
      ]),
  ...(length === undefined ? [] : [lengthSlider(from + 2, length, steps)]),
];

export const turnedTo = (played: ListedNote, what: Turned, value: number, steps: number) => {
  if (what === 'loudness') return inRange(value, PERCENT_A_CLICK / 100);
  const slider = noteSliders(played, 0, steps)[TURNS.indexOf(what)];
  if (!slider) return undefined;
  const at = chosenAt(slider.choices, value);
  if (what === 'note') return at;
  return lengthsUpTo(steps)[ownAt(slider, at)];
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
