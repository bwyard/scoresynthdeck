import { chosenAt, listedSlider, listSlider, ownAt, type Slider, sliderOf } from './dials';
import type { Listed } from './listing';
import { lengthText, loudnessText } from './listing-text';
import { inRange, noteName } from './notes';

const NOTES = 128;
/** One click of a knob, for the loudness. */
const LOUDER = 5;
const SHORTEST = 0.5;

/** What a knob can change about a note. */
export type Turned = 'note' | 'loudness' | 'length';

const lengthsUpTo = (steps: number) => [
  SHORTEST,
  ...Array.from({ length: steps }, (_, at) => at + 1),
];
/** The next one in a list that goes up, also from one that is between two of them. */
export const nextIn = (all: readonly number[], now: number, clicks: number) => {
  const at =
    clicks > 0 ? all.findLastIndex((one) => one <= now) : all.findIndex((one) => one >= now);
  const from = at < 0 && clicks < 0 ? all.length : at;
  return all[inRange(from + clicks, 0, all.length - 1)] ?? now;
};
/** To the next round number, so that every loudness can be found again. */
const louder = (loudness: number, clicks: number) => {
  const now = (loudness * 100) / LOUDER;
  const from = clicks > 0 ? Math.floor(now + 1e-3) : Math.ceil(now - 1e-3);
  return inRange((from + clicks) * LOUDER, LOUDER, 100) / 100;
};

/** What a note becomes when a knob is turned by some clicks. Nothing when it has no such thing. */
export const turnedBy = (played: Listed, what: Turned, clicks: number, steps: number) => {
  const now = played[what];
  if (now === undefined) return undefined;
  if (what === 'note') return inRange(now + clicks, 0, NOTES - 1);
  return what === 'loudness' ? louder(now, clicks) : nextIn(lengthsUpTo(steps), now, clicks);
};

const noteNames = Array.from({ length: NOTES }, (_, note) => noteName(note));
/** What the knobs after the first one do to a note, in their order. */
export const TURNS: readonly Turned[] = ['note', 'loudness', 'length'];

/** A note that was played has a length of its own. */
const lengthSlider = (knob: number, length: number, steps: number) => {
  const all = lengthsUpTo(steps);
  return listedSlider(
    { name: 'Length', knob },
    { names: all.map(String), at: all.indexOf(length), text: lengthText(length) },
  );
};

/** The knobs for a note. `from` is the first of them. */
export const noteSliders = (
  { note, loudness, length }: Listed,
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

/** What a note becomes when a knob is turned to a place, from 0 to 1. */
export const turnedTo = (played: Listed, what: Turned, value: number, steps: number) => {
  if (what === 'loudness') return inRange(value, LOUDER / 100);
  const slider = noteSliders(played, 0, steps)[TURNS.indexOf(what)];
  if (!slider) return undefined;
  const at = chosenAt(slider.choices, value);
  if (what === 'note') return at;
  return lengthsUpTo(steps)[ownAt(slider, at)];
};
