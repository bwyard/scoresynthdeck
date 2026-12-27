import type { Store } from './buttons.svelte';

/** The two pages a computer can work on: the deck as it is built, or one with more to click and type. */
export type Page = 'deck' | 'controls';
const KEY = 'page';

/** Which of the two somebody used last. The deck is the first one. */
export const createDesk = (store: Store) => {
  let page = $state<Page>(store.getItem(KEY) === 'controls' ? 'controls' : 'deck');
  return {
    get page() {
      return page;
    },
    show: (next: Page) => {
      page = next;
      store.setItem(KEY, next);
    },
  };
};
