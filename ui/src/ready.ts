import type { Group } from './types/Group';
import type { Part } from './types/Part';
import type { Preset } from './types/Preset';
import type { Sound } from './types/Sound';

/** How far a knob may be from its place and still be the same sound. */
const CLOSE = 0.002;

/** Everything there is to pick from. */
export type Shelf = {
  readonly groups: readonly Group[];
  readonly sounds: readonly Sound[];
};
/** Where a sound was picked: among the ready-made ones, or among the synths of "Make your own". */
export type Place = { readonly list: 'ready' | 'own'; readonly at: number };

export const OWN = 'Make your own';

export const allOf = (groups: readonly Group[]) => groups.flatMap(({ presets }) => presets);

/** How far the knobs of a part are from a ready-made sound. Knobs that do nothing do not count. */
const distance = ({ sounds }: Shelf, part: Part, { sound, knobs }: Preset) =>
  sound === part.sound
    ? Math.max(
        ...knobs
          .slice(0, sounds[sound]?.dials.length)
          .map((value, at) => Math.abs(value - (part.knobs[at] ?? 0))),
      )
    : Infinity;

export const isExactly = (shelf: Shelf, part: Part, preset: Preset) =>
  distance(shelf, part, preset) < CLOSE;

/** The ready-made sound that is most like a part, or else its synth. */
export const placeOf = (shelf: Shelf, part: Part): Place => {
  const distances = allOf(shelf.groups).map((preset) => distance(shelf, part, preset));
  const least = Math.min(...distances);
  return least < Infinity
    ? { list: 'ready', at: distances.indexOf(least) }
    : { list: 'own', at: part.sound };
};

const listOf = ({ groups, sounds }: Shelf, { list }: Place): readonly { name: string }[] =>
  list === 'ready' ? allOf(groups) : sounds;

export const presetAt = ({ groups }: Shelf, { list, at }: Place) =>
  list === 'ready' ? allOf(groups)[at] : undefined;

export const nameAt = (shelf: Shelf, place: Place) => listOf(shelf, place)[place.at]?.name;

/** The place a number of sounds further, round and round. */
export const further = (shelf: Shelf, { list, at }: Place, by: number): Place => {
  const count = Math.max(listOf(shelf, { list, at }).length, 1);
  return { list, at: (at + by + count) % count };
};

/** The number of the group a place is in. "Make your own" comes after all the others. */
export const groupAt = (shelf: Shelf, place: Place) => {
  const preset = presetAt(shelf, place);
  const at = shelf.groups.findIndex(({ presets }) => preset && presets.includes(preset));
  return at < 0 ? shelf.groups.length : at;
};
