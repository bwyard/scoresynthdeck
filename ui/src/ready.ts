import { keptAs, keyOf } from './kept';
import { cutOf } from './samples';
import type { Group } from './types/Group';
import type { KeptSound } from './types/KeptSound';
import type { OwnSample } from './types/OwnSample';
import type { Part } from './types/Part';
import type { Preset } from './types/Preset';
import type { Sound } from './types/Sound';
import type { Switch } from './types/Switch';

/** How far a knob may be from its place and still be the same sound. */
const CLOSE = 0.002;

/** Where a sound was picked: among the ready-made ones, the synths of "Make your own", the own samples or kept sounds. */
export type Place = {
  readonly list: 'ready' | 'own' | 'sample' | 'mine';
  /** Its number in the list. For a sample or a kept sound it is the one that never changes. */
  readonly at: number;
  /** Set when it was picked in the favourites, so that Previous and Next stay there. */
  readonly inFavourites?: true;
};
/** A sound to pick, and the group it is in. */
export type Entry = {
  readonly place: Place;
  readonly name: string;
  readonly group: string;
  /** Why it can't be used, if it can't. */
  readonly problem?: string;
  /** The sounds of a group that are near to each other. A synth is in the family of its switch. */
  readonly family?: string;
  /** Whether it shows as soon as its group is opened. */
  readonly isStarter?: boolean;
  /** What makes it, and the switch that hides it. */
  readonly synth?: string;
  readonly switchId?: string | null;
};
/** Everything there is to pick from. */
type Stock = {
  readonly groups: readonly Group[];
  readonly sounds: readonly Sound[];
  readonly switches?: readonly Switch[];
  readonly samples?: readonly OwnSample[];
  /** Sounds that somebody changed and kept. */
  readonly mine?: readonly KeptSound[];
};
type Listed = { readonly at: number; readonly preset: Preset };
/** Made once for everything there is, because there can be many hundreds of sounds. */
type Index = {
  readonly entries: readonly Entry[];
  readonly byPlace: ReadonlyMap<string, Entry>;
  readonly byName: ReadonlyMap<string, Entry>;
  readonly byGroup: ReadonlyMap<string, readonly Entry[]>;
  readonly byList: ReadonlyMap<string, readonly Entry[]>;
  readonly presets: readonly Preset[];
  /** The ready-made sounds of every synth. */
  readonly bySynth: ReadonlyMap<number, readonly Listed[]>;
};
export type Shelf = Stock & {
  readonly index: Index;
  readonly favourites?: readonly Place[];
  /** What was chosen last, the newest first. */
  readonly recent?: readonly Place[];
  /** The switches that are off. */
  readonly off?: readonly string[];
};

export const OWN = 'Make your own';
export const FAVOURITES = 'Favorites';
export const RECENT = 'Recent';
export const SAMPLES = 'My samples';
export const MINE = 'My sounds';
export const FIND = 'Find a sound';

export const isSame = (a: Place | undefined, b: Place | undefined) =>
  a?.list === b?.list && a?.at === b?.at;
const placeKey = ({ list, at }: Place) => `${list} ${String(at)}`;

/** A damaged file does not always say what it is called. */
export const keptName = ({ name }: KeptSound) => name || 'Sound without a name';

/** The ready-made sounds, in the order of the screen. */
const readyEntries = ({ groups, sounds }: Stock): readonly Entry[] =>
  groups
    .flatMap(({ name, presets }) => presets.map((preset) => ({ ...preset, group: name })))
    .map(({ name, group, family, isStarter, sound }, at) => ({
      place: { list: 'ready', at },
      name,
      group,
      family,
      isStarter,
      synth: sounds[sound]?.name ?? '',
      switchId: sounds[sound]?.switchId ?? null,
    }));

/** The synths, one switch after another. */
const ownEntries = ({ sounds, switches = [] }: Stock): readonly Entry[] => {
  const all = sounds.map(
    ({ name, switchId }, at): Entry => ({
      place: { list: 'own', at },
      name,
      group: OWN,
      switchId,
      family: switches.find(({ id }) => id === switchId)?.name ?? '',
    }),
  );
  const orderOf = ({ switchId }: Entry) => switches.findIndex(({ id }) => id === switchId);
  return all.toSorted((a, b) => orderOf(a) - orderOf(b));
};

/** Every sound once, group by group, with the synths of "Make your own" at the end. */
const entriesOf = (stock: Stock): readonly Entry[] => [
  ...readyEntries(stock),
  ...(stock.samples ?? []).map(({ name, id }) => ({
    name,
    group: SAMPLES,
    place: { list: 'sample', at: id } as const,
  })),
  ...(stock.mine ?? []).map((kept) => ({
    name: keptName(kept),
    group: MINE,
    place: { list: 'mine', at: kept.id } as const,
    ...(kept.problem === null ? {} : { problem: kept.problem }),
  })),
  ...ownEntries(stock),
];

const groupedBy = <Item, Key>(items: readonly Item[], keyFor: (item: Item) => Key) => {
  const keyed = items.map((item) => ({ item, key: keyFor(item) }));
  const itemsWith = (wanted: Key) =>
    keyed.filter(({ key }) => key === wanted).map(({ item }) => item);
  return new Map([...new Set(keyed.map(({ key }) => key))].map((key) => [key, itemsWith(key)]));
};
/** The first one with a key counts. */
const firstBy = (entries: readonly Entry[], keyFor: (entry: Entry) => string) =>
  new Map(entries.toReversed().map((entry) => [keyFor(entry), entry]));

/** Puts everything there is on the shelf. */
export const shelfOf = (stock: Stock): Shelf => {
  const entries = entriesOf(stock);
  const presets = stock.groups.flatMap((group) => group.presets);
  return {
    ...stock,
    index: {
      entries,
      presets,
      byPlace: firstBy(entries, ({ place }) => placeKey(place)),
      byName: firstBy(entries, (entry) => keyOf(keptAs(entry))),
      byGroup: groupedBy(entries, ({ group }) => group),
      byList: groupedBy(entries, ({ place }) => place.list),
      bySynth: groupedBy(
        presets.map((preset, at) => ({ preset, at })),
        ({ preset }) => preset.sound,
      ),
    },
  };
};

export const allEntries = ({ index }: Shelf) => index.entries;
export const entryAt = ({ index }: Shelf, place: Place) => index.byPlace.get(placeKey(place));

/** What makes it, when that is not its name already. */
export const synthOf = ({ name, synth }: Entry) => synth !== name && synth;

/** Whether somebody turned off the synth that makes it. */
export const isOff = ({ off = [] }: Shelf, { switchId }: Entry) =>
  off.some((id) => id === switchId);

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
  const all = shelf.index.bySynth.get(part.sound) ?? [];
  const distances = all.map(({ preset }) => distance(shelf, part, preset));
  const nearest = all[distances.indexOf(Math.min(...distances))];
  return nearest ? { list: 'ready', at: nearest.at } : { list: 'own', at: part.sound };
};

export const presetAt = ({ index }: Shelf, { list, at }: Place) =>
  list === 'ready' ? index.presets[at] : undefined;

export const nameAt = (shelf: Shelf, place: Place) => {
  const entry = entryAt(shelf, place);
  return entry?.problem === undefined ? entry?.name : undefined;
};

/** Which favourite a place is, if it was picked there and still is one. */
const favouriteAt = ({ favourites = [] }: Shelf, place: Place) =>
  place.inFavourites ? favourites.findIndex((favourite) => isSame(favourite, place)) : -1;

/** The place a number of sounds further, round and round, past what is hidden or can't be used. */
export const further = (shelf: Shelf, place: Place, by: number): Place => {
  const favourites = (shelf.favourites ?? []).filter((one) => nameAt(shelf, one) !== undefined);
  const favourite = favouriteAt({ ...shelf, favourites }, place);
  const next = favourites[(favourite + by + favourites.length) % favourites.length];
  if (favourite >= 0 && next) return next;
  const all = shelf.index.byList.get(place.list) ?? [];
  const usable = all.filter(
    (entry) => entry.problem === undefined && (isSame(entry.place, place) || !isOff(shelf, entry)),
  );
  const at = usable.findIndex((entry) => isSame(entry.place, place));
  return usable[(at + by + usable.length) % usable.length]?.place ?? place;
};

const placesIn = ({ favourites = [], recent = [] }: Shelf, group: string) =>
  ({ [FAVOURITES]: favourites, [RECENT]: recent })[group];

/** What shows in a group. A favourite keeps the name of the group it comes from. What plays `now` always shows. */
export const entriesIn = (shelf: Shelf, group: string, now?: Place): readonly Entry[] => {
  const places = placesIn(shelf, group);
  if (places)
    return places.flatMap((place) => {
      const entry = entryAt(shelf, place);
      return entry ? [{ ...entry, place }] : [];
    });
  const all = shelf.index.byGroup.get(group) ?? [];
  return all.filter((entry) => !isOff(shelf, entry) || isSame(entry.place, now));
};

/** How many of a group are hidden, because their synth is off. */
export const hiddenIn = (shelf: Shelf, group: string, now?: Place) =>
  placesIn(shelf, group)
    ? 0
    : (shelf.index.byGroup.get(group)?.length ?? 0) - entriesIn(shelf, group, now).length;

/** The names of all groups, in the order of the screen. */
export const groupNames = ({ groups }: Shelf) => [
  FAVOURITES,
  RECENT,
  SAMPLES,
  MINE,
  ...groups.map(({ name }) => name),
  OWN,
];

/** The name of the group a place is in. */
export const groupAt = (shelf: Shelf, place: Place) => {
  if (favouriteAt(shelf, place) >= 0) return FAVOURITES;
  // One that was taken off the list is still a sample.
  if (place.list === 'sample') return SAMPLES;
  if (place.list === 'mine') return MINE;
  return entryAt(shelf, place)?.group ?? OWN;
};

/** A few sounds with a name above them. */
export type Family = { readonly name: string; readonly entries: readonly Entry[] };
/** Sounds with their family, in the order they come. */
export const familiesOf = (entries: readonly Entry[]): readonly Family[] =>
  [...groupedBy(entries, ({ family = '' }) => family)].map(([name, all]) => ({
    name,
    entries: all,
  }));
