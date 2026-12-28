import type { Store } from './buttons.svelte';
import { foundOn, type Kept, keptAs, keyOf, readKept } from './kept';
import { entryAt, type Place, type Shelf } from './ready';

const KEY = 'recent';
const MOST = 12;

type Tried = { readonly part: number; readonly kept: Kept };

/**
 * The sounds that somebody chose last, the newest first. They belong to this deck, and no song knows of them.
 * The list stays as it is while somebody looks at it, and only the last sound of every pad gets on it.
 */
export const createRecent = (store: Store) => {
  let names = $state.raw<readonly Kept[]>(readKept(store.getItem(KEY)).slice(0, MOST));
  let tried: readonly Tried[] = [];

  const withTried = (): readonly Kept[] => {
    const all = [...tried.map(({ kept }) => kept).toReversed(), ...names];
    const keys = all.map(keyOf);
    return all.filter((kept, at) => keys.indexOf(keyOf(kept)) === at).slice(0, MOST);
  };
  const others = (part: number) => tried.filter((one) => one.part !== part);
  const keep = (next: readonly Tried[]) => {
    tried = next;
    store.setItem(KEY, JSON.stringify(withTried()));
  };

  return {
    placesOn: (shelf: Shelf): readonly Place[] => foundOn(shelf, names).map(({ place }) => place),
    /** A part got this sound. */
    chose: (shelf: Shelf, part: number, place: Place) => {
      const entry = entryAt(shelf, place);
      if (entry) keep([...others(part), { part, kept: keptAs(entry) }]);
    },
    /** A part got back what it had. */
    took: (part: number) => {
      keep(others(part));
    },
    /** Shows the new ones too, now that nobody looks. */
    renew: () => {
      names = withTried();
      tried = [];
    },
  };
};

export type Recent = ReturnType<typeof createRecent>;
