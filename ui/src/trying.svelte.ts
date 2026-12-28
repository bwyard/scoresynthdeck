import type { Store } from './buttons.svelte';
import { COMPARED } from './device/chosen';
import { PLANNED, PLANNED_AT } from './device/decks';
import { type LayoutId, LAYOUTS } from './device/layouts';

type Choice = {
  readonly layout: LayoutId;
  /** Which of the screens to compare. */
  readonly size: number;
  readonly isTrueSize: boolean;
};
const KEY = 'trying';
const START: Choice = { layout: 'now', size: PLANNED_AT, isTrueSize: false };
const TRUE = 'true size';

const inchesAt = (size: number) => String(COMPARED[size]?.panel.inches ?? PLANNED);
const write = ({ layout, size, isTrueSize }: Choice) =>
  [layout, inchesAt(size), ...(isTrueSize ? [TRUE] : [])].join(',');
/** What was kept. Anything that is unknown is as at the start. */
const read = (text: string | null): Choice => {
  const [id, inches, last] = (text ?? '').split(',');
  const size = COMPARED.findIndex(({ panel }) => String(panel.inches) === inches);
  return {
    layout: LAYOUTS.find((layout) => layout.id === id)?.id ?? START.layout,
    size: size < 0 ? START.size : size,
    isTrueSize: last === TRUE,
  };
};

/** Which places for the buttons and which size somebody tries. It is kept on this computer, and never in a song. */
export const createTrying = (store: Store) => {
  let kept = $state.raw(read(store.getItem(KEY)));
  const change = (next: Partial<Choice>) => {
    kept = { ...kept, ...next };
    store.setItem(KEY, write(kept));
  };
  const isPlanned = $derived(kept.size === PLANNED_AT);
  /** The other places are only worked out for the planned size. */
  const layout = $derived(
    LAYOUTS.filter(({ id }) => id === (isPlanned ? kept.layout : START.layout)).reduce(
      (one) => one,
    ),
  );
  return {
    get layout() {
      return layout;
    },
    get size() {
      return kept.size;
    },
    get isPlanned() {
      return isPlanned;
    },
    get isTrueSize() {
      return kept.isTrueSize;
    },
    get isStart() {
      return write(kept) === write(START);
    },
    get deck() {
      return isPlanned ? layout.deck : (COMPARED[kept.size] ?? layout.deck);
    },
    change,
    reset: () => {
      change(START);
    },
  };
};
export type Trying = ReturnType<typeof createTrying>;
