import type { Store } from './buttons.svelte';
import { allEntries, type Entry, isSame, type Place, type Shelf } from './ready';

/** A name stays right when the list of sounds changes. Some synths are called like a ready-made sound. */
type Kept = { readonly list: Place['list']; readonly name: string };

const KEY = 'favourites';
const LISTS: readonly Place['list'][] = ['ready', 'own', 'sample', 'mine'];

const isKept = (thing: unknown): thing is Kept =>
  typeof thing === 'object' &&
  thing !== null &&
  'list' in thing &&
  'name' in thing &&
  LISTS.some((list) => list === thing.list) &&
  typeof thing.name === 'string';

/** The names that were kept, without anything that is damaged. */
const read = (text: string | null): readonly Kept[] => {
  try {
    const kept: unknown = JSON.parse(text ?? '[]');
    return Array.isArray(kept) ? kept.filter(isKept) : [];
  } catch {
    return [];
  }
};

/** A sample or a kept sound can get another name, so it is known by its number. */
const keptAs = ({ place: { list, at }, name }: Entry): Kept => ({
  list,
  name: list === 'sample' || list === 'mine' ? String(at) : name,
});
const isCalled = (entry: Entry, kept: Kept) => {
  const { list, name } = keptAs(entry);
  return list === kept.list && name === kept.name;
};

/** The sounds somebody likes best, in the order they were added. They are kept in `store`. */
export const createFavourites = (store: Store) => {
  let names = $state.raw(read(store.getItem(KEY)));

  /** Where they are now. Every one is there once, and a sound that no longer exists is not. */
  const placesOn = (shelf: Shelf): readonly Place[] => {
    const all = allEntries(shelf);
    return names
      .flatMap((kept) => all.find((entry) => isCalled(entry, kept)) ?? [])
      .filter((entry, at, found) => found.indexOf(entry) === at)
      .map(({ place }) => ({ ...place, inFavourites: true }));
  };
  return {
    placesOn,
    /** Adds a sound, or takes it away. */
    toggle: (shelf: Shelf, place: Place) => {
      const before = placesOn(shelf);
      const without = before.filter((favourite) => !isSame(favourite, place));
      const next = without.length < before.length ? without : [...before, place];
      const all = allEntries(shelf);
      names = next
        .flatMap((one) => all.find((entry) => isSame(entry.place, one)) ?? [])
        .map(keptAs);
      store.setItem(KEY, JSON.stringify(names));
    },
  };
};
