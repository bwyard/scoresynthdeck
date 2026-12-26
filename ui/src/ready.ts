import type { Group } from './types/Group';
import type { Part } from './types/Part';
import type { Preset } from './types/Preset';
import type { Sound } from './types/Sound';

/** How far a knob may be from its place and still be the same sound. */
const CLOSE = 0.002;

/** Where a sound was picked: among the ready-made ones, or among the synths of "Make your own". */
export type Place = {
  readonly list: 'ready' | 'own';
  readonly at: number;
  /** Set when it was picked in the favourites, so that Previous and Next stay there. */
  readonly inFavourites?: true;
};
/** Everything there is to pick from. */
export type Shelf = {
  readonly groups: readonly Group[];
  readonly sounds: readonly Sound[];
  readonly favourites?: readonly Place[];
};
/** A sound to pick, and the group it is in. */
export type Entry = { readonly place: Place; readonly name: string; readonly group: string };

export const OWN = 'Make your own';
export const FAVOURITES = 'Favourites';
export const FIND = 'Find a sound';

export const isSame = (a: Place | undefined, b: Place | undefined) =>
  a?.list === b?.list && a?.at === b?.at;

const allOf = (groups: readonly Group[]) => groups.flatMap(({ presets }) => presets);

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

/** Which favourite a place is, if it was picked there and still is one. */
const favouriteAt = ({ favourites = [] }: Shelf, place: Place) =>
  place.inFavourites ? favourites.findIndex((favourite) => isSame(favourite, place)) : -1;

/** The place a number of sounds further, round and round. */
export const further = (shelf: Shelf, place: Place, by: number): Place => {
  const { favourites = [] } = shelf;
  const favourite = favouriteAt(shelf, place);
  const next = favourites[(favourite + by + favourites.length) % favourites.length];
  if (favourite >= 0 && next) return next;
  const { list, at } = place;
  const count = Math.max(listOf(shelf, place).length, 1);
  return { list, at: (at + by + count) % count };
};

/** Every sound once, group by group, with the synths of "Make your own" at the end. */
export const allEntries = ({ groups, sounds }: Shelf): readonly Entry[] => [
  ...groups
    .flatMap(({ name: group, presets }) => presets.map(({ name }) => ({ name, group })))
    .map((entry, at) => ({ ...entry, place: { list: 'ready', at } as const })),
  ...sounds.map(({ name }, at) => ({ name, group: OWN, place: { list: 'own', at } as const })),
];

/** What is in a group. A favourite keeps the name of the group it comes from. */
export const entriesIn = (shelf: Shelf, group: string): readonly Entry[] => {
  const all = allEntries(shelf);
  if (group !== FAVOURITES) return all.filter((entry) => entry.group === group);
  return (shelf.favourites ?? []).flatMap((place) =>
    all.filter((entry) => isSame(entry.place, place)).map((entry) => ({ ...entry, place })),
  );
};

/** The names of all groups, in the order of the screen. */
export const groupNames = ({ groups }: Shelf) => [
  FAVOURITES,
  ...groups.map(({ name }) => name),
  OWN,
];

/** The name of the group a place is in. */
export const groupAt = (shelf: Shelf, place: Place) =>
  favouriteAt(shelf, place) >= 0
    ? FAVOURITES
    : (allEntries(shelf).find((entry) => isSame(entry.place, place))?.group ?? OWN);
