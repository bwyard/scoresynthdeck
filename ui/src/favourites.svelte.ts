import type { Store } from './buttons.svelte';
import { foundOn, keptAs, readKept } from './kept';
import { entryAt, isSame, type Place, type Shelf } from './ready';

const KEY = 'favourites';

/** The sounds somebody likes best, in the order they were added. They are kept in `store`. */
export const createFavourites = (store: Store) => {
  let names = $state.raw(readKept(store.getItem(KEY)));

  const placesOn = (shelf: Shelf): readonly Place[] =>
    foundOn(shelf, names).map(({ place }) => ({ ...place, inFavourites: true }));
  return {
    placesOn,
    /** Adds a sound, or takes it away. */
    toggle: (shelf: Shelf, place: Place) => {
      const before = placesOn(shelf);
      const without = before.filter((favourite) => !isSame(favourite, place));
      const next = without.length < before.length ? without : [...before, place];
      names = next.flatMap((one) => entryAt(shelf, one) ?? []).map(keptAs);
      store.setItem(KEY, JSON.stringify(names));
    },
  };
};
