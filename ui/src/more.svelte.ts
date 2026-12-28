import type { Listing } from './listing.svelte';

/** The box over a page: everything that is needed less often, or the list of layers. */
export type Box = 'more' | 'list';

type Around = {
  readonly isNotes: () => boolean;
  readonly listing: Pick<Listing, 'panel' | 'showMore'>;
};

export const createMore = ({ isNotes, listing }: Around) => {
  let box = $state<Box | undefined>();
  const open = $derived.by((): Box | undefined => {
    // There the knobs change with it, and a copy opens it because of Paste.
    if (isNotes() && listing.panel === 'more') return 'more';
    return isNotes() && box === 'more' ? undefined : box;
  });
  const show = (next: Box | undefined) => {
    box = next;
    if (isNotes()) listing.showMore(next === 'more');
  };
  return {
    get box() {
      return open;
    },
    open: (next: Box = 'more') => {
      show(next);
    },
    close: () => {
      show(undefined);
    },
  };
};

export type More = ReturnType<typeof createMore>;
