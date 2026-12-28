import type { Store } from './buttons.svelte';

const YES = 'yes';

/** The pages begin with little on them. This is what somebody chose to see, and it stays that way. */
export const createCalm = (store: Store) => {
  let kept = $state.raw<Readonly<Record<string, boolean>>>({});
  const has = (what: string) => kept[what] ?? store.getItem(`calm ${what}`) === YES;
  const keep = (what: string, isOn: boolean) => {
    if (has(what) === isOn) return;
    kept = { ...kept, [what]: isOn };
    store.setItem(`calm ${what}`, isOn ? YES : '');
  };
  return {
    has,
    toggle: (what: string) => {
      keep(what, !has(what));
    },
    /** The one hint of a page, until somebody did what it says. */
    hint: (page: string, text: string) => (has(`used ${page}`) ? undefined : text),
    use: (page: string) => {
      keep(`used ${page}`, true);
    },
  };
};

export type Calm = ReturnType<typeof createCalm>;
