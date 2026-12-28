import type { Store } from './buttons.svelte';

/** What a page only shows to who wants it, and the hints that somebody does not need any more. */
export type Kept = 'every line' | 'other sounds' | 'used build' | 'used beat' | 'used notes';
const YES = 'yes';

/** The pages begin with little on them. This is what somebody chose to see, and it stays that way. */
export const createCalm = (store: Store) => {
  let kept = $state.raw<Partial<Record<Kept, boolean>>>({});
  const has = (what: Kept) => kept[what] ?? store.getItem(`calm ${what}`) === YES;
  const keep = (what: Kept, isOn: boolean) => {
    if (has(what) === isOn) return;
    kept = { ...kept, [what]: isOn };
    store.setItem(`calm ${what}`, isOn ? YES : '');
  };
  return {
    has,
    toggle: (what: Kept) => {
      keep(what, !has(what));
    },
    /** Somebody did what the hint of a page says. */
    use: (page: 'build' | 'beat' | 'notes') => {
      keep(`used ${page}`, true);
    },
  };
};

export type Calm = ReturnType<typeof createCalm>;
