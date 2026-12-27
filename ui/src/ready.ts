import type { Group } from './types/Group';
import type { Part } from './types/Part';
import { cutOf } from './samples';
import type { OwnSample } from './types/OwnSample';
import type { Preset } from './types/Preset';
import type { Sound } from './types/Sound';

/** How far a knob may be from its place and still be the same sound. */
const CLOSE = 0.002;

/** Where a sound was picked: among the ready-made ones, the synths of "Make your own", or the own samples. */
export type Place = {
  readonly list: 'ready' | 'own' | 'sample';
  /** Its number in the list. For a sample it is the one that never changes. */
  readonly at: number;
  /** Set when it was picked in the favourites, so that Previous and Next stay there. */
  readonly inFavourites?: true;
};
/** Everything there is to pick from. */
export type Shelf = {
  readonly groups: readonly Group[];
  readonly sounds: readonly Sound[];
  readonly samples?: readonly OwnSample[];
  readonly favourites?: readonly Place[];
};
/** A sound to pick, and the group it is in. */
export type Entry = { readonly place: Place; readonly name: string; readonly group: string };

export const OWN = 'Make your own';
export const FAVOURITES = 'Favourites';
export const SAMPLES = 'My samples';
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

/** Where a sample is, when a part plays one. */
export const samplePlace = (part: Part | undefined): Place | undefined => {
  const cut = cutOf(part);
  return cut && { list: 'sample', at: cut.id };
};

/** The ready-made sound that is most like a part, or else its synth. */
export const placeOf = (shelf: Shelf, part: Part): Place => {
  const sample = samplePlace(part);
  if (sample) return sample;
  const distances = allOf(shelf.groups).map((preset) => distance(shelf, part, preset));
  const least = Math.min(...distances);
  return least < Infinity
    ? { list: 'ready', at: distances.indexOf(least) }
    : { list: 'own', at: part.sound };
};

const listOf = (
  { groups, sounds, samples = [] }: Shelf,
  { list }: Place,
): readonly { readonly name: string }[] =>
  ({ ready: allOf(groups), own: sounds, sample: samples })[list];
/** Where a place is in its list, counted from the first one. */
const indexOf = ({ samples = [] }: Shelf, { list, at }: Place) =>
  list === 'sample' ? samples.findIndex(({ id }) => id === at) : at;
const placeIn = ({ samples = [] }: Shelf, list: Place['list'], index: number): Place => ({
  list,
  at: list === 'sample' ? (samples[index]?.id ?? 0) : index,
});

export const presetAt = ({ groups }: Shelf, { list, at }: Place) =>
  list === 'ready' ? allOf(groups)[at] : undefined;

export const nameAt = (shelf: Shelf, place: Place) =>
  listOf(shelf, place)[indexOf(shelf, place)]?.name;

/** Which favourite a place is, if it was picked there and still is one. */
const favouriteAt = ({ favourites = [] }: Shelf, place: Place) =>
  place.inFavourites ? favourites.findIndex((favourite) => isSame(favourite, place)) : -1;

/** The place a number of sounds further, round and round. */
export const further = (shelf: Shelf, place: Place, by: number): Place => {
  const { favourites = [] } = shelf;
  const favourite = favouriteAt(shelf, place);
  const next = favourites[(favourite + by + favourites.length) % favourites.length];
  if (favourite >= 0 && next) return next;
  const count = Math.max(listOf(shelf, place).length, 1);
  return placeIn(shelf, place.list, (indexOf(shelf, place) + by + count) % count);
};

/** Every sound once, group by group, with the synths of "Make your own" at the end. */
export const allEntries = ({ groups, sounds, samples = [] }: Shelf): readonly Entry[] => [
  ...groups
    .flatMap(({ name: group, presets }) => presets.map(({ name }) => ({ name, group })))
    .map((entry, at) => ({ ...entry, place: { list: 'ready', at } as const })),
  ...samples.map(({ name, id }) => ({
    name,
    group: SAMPLES,
    place: { list: 'sample', at: id } as const,
  })),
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
  SAMPLES,
  ...groups.map(({ name }) => name),
  OWN,
];

/** The name of the group a place is in. */
export const groupAt = (shelf: Shelf, place: Place) => {
  if (favouriteAt(shelf, place) >= 0) return FAVOURITES;
  // One that was taken off the list is still a sample.
  if (place.list === 'sample') return SAMPLES;
  return allEntries(shelf).find((entry) => isSame(entry.place, place))?.group ?? OWN;
};
