/**
 * The box over a page: everything that is needed less often, what it can show, what a part is called, or
 * letters to type that.
 */
export type Box = 'more' | 'list' | 'name' | 'ownName';

export type List = {
  readonly name: string;
  readonly names: readonly string[];
  readonly at: number;
  readonly pick: (at: number) => void;
};
/** A page where the knobs change with the box, or that has a list. */
export type Paged = {
  readonly isMore: boolean;
  readonly showMore: (isShown: boolean) => void;
  readonly list: List;
};

export const createMore = (page: () => Paged | undefined) => {
  let box = $state<Box | undefined>();
  const open = $derived.by((): Box | undefined => {
    const paged = page();
    if (!paged) return box === 'list' ? undefined : box;
    // The page can open it too, such as after a copy, because of Paste.
    if (paged.isMore) return 'more';
    return box === 'list' ? box : undefined;
  });
  const show = (next: Box | undefined) => {
    box = next;
    page()?.showMore(next === 'more');
  };
  return {
    get box() {
      return open;
    },
    get list() {
      return page()?.list;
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
