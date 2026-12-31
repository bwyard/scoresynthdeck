import { chanceText } from './chance';
import { barOf, type Row, stepInBarOf, type When } from './listing';
import { noteName } from './notes';
import { STEP_TICKS, STEPS } from './song';
import type { Layer } from './types/Layer';

export const spotText = (when: When) =>
  `Bar ${String(barOf(when))}, step ${String(stepInBarOf(when))}`;

/** The length in steps, with one number behind the point when it is not a whole one. */
export const lengthText = (length: number) => String(Math.max(Math.round(length * 10) / 10, 0.1));
export const loudnessText = (loudness: number) => String(Math.round(loudness * 100));

/** Everything about a line, for who can't see it. */
export const rowText = (row: Row) => {
  const { played } = row;
  if (!played) return `${spotText(row)}, empty`;
  const { note, loudness, length, chance, sound, late } = played;
  return [
    spotText(row),
    noteName(note),
    loudness === undefined ? undefined : `loudness ${loudnessText(loudness)}`,
    length === undefined ? undefined : `length ${lengthText(length)}`,
    chance === undefined ? undefined : `plays ${chanceText(chance)}`,
    sound,
    late,
  ]
    .filter((text) => text !== undefined)
    .join(', ');
};

/** Why a layer has no lines, if it has none. */
export const closedText = ({ notes, sounds, lines, sweep, voice }: Layer) => {
  if (sweep) return 'This turns a knob. It has no notes to change.';
  if (notes.length > 0 || voice || sounds.length === 0) return undefined;
  return lines.length > 0
    ? 'This is a line of the theremin. You can change it in Theremin, with Draw.'
    : 'This is what the microphone recorded. It has no notes to change.';
};

/** What is in a layer but not in the list. */
export const USUAL = 'OK adds or takes out a note';
export const hiddenText = ({ notes, lines }: Layer, bars: number) => {
  const after = notes.filter(({ at }) => at >= bars * STEPS * STEP_TICKS).length;
  if (after > 0) return `${String(after)} more after the end`;
  if (lines.length > 0) return 'The theremin plays here too';
  return USUAL;
};
