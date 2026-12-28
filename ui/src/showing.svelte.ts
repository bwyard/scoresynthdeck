import type { Store } from './buttons.svelte';
import type { Switch } from './types/Switch';

type Around = {
  readonly store: Store;
  readonly switches: () => readonly Switch[];
  /** Whether somebody plays for others and nothing may be lost. */
  readonly isLocked: () => boolean;
  readonly say: (message: string) => void;
};
type Answers = Readonly<Record<string, boolean>>;

/** What somebody chose. */
const CHOSEN = 'shows';
/** What a switch that starts off became for somebody who did not choose, so that it is only asked once. */
const BEGAN = 'showsAtFirst';

/** What is damaged was never there. */
const read = (text: string | null): Answers => {
  try {
    const kept: unknown = JSON.parse(text ?? '{}');
    if (typeof kept !== 'object' || kept === null) return {};
    return Object.fromEntries(
      Object.entries(kept).filter((one): one is [string, boolean] => typeof one[1] === 'boolean'),
    );
  } catch {
    return {};
  }
};

/** Which synths show their sounds. Off only hides them where somebody looks for one: nothing is taken away. */
export const createShowing = ({ store, switches, isLocked, say }: Around) => {
  let chosen = $state.raw(read(store.getItem(CHOSEN)));
  let began = $state.raw(read(store.getItem(BEGAN)));
  /** Until it is known whether somebody uses a switch that starts off, it is on. */
  const isOn = ({ id, startsOn }: Switch) => chosen[id] ?? (startsOn || (began[id] ?? true));
  const off = $derived(
    switches()
      .filter((one) => !isOn(one))
      .map(({ id }) => id),
  );

  return {
    /** The switches that are off. */
    get off() {
      return off;
    },
    get text() {
      const all = switches().length;
      const on = all - off.length;
      return on === all ? 'All of them' : `${String(on)} of ${String(all)} kinds are on`;
    },
    isOn,
    toggle: (one: Switch) => {
      if (isLocked()) {
        say('Not changed: it is locked. Turn the lock off in Settings, Playing live');
        return;
      }
      chosen = { ...chosen, [one.id]: !isOn(one) };
      store.setItem(CHOSEN, JSON.stringify(chosen));
    },
    /**
     * A new version can have a switch start off that was on before. It stays on for somebody who ever touched a switch,
     * and for somebody who has something with it. When nobody can say what is used, it is asked again the next time.
     */
    settle: async (used: () => Promise<readonly string[]>) => {
      const isOpen = ({ id, startsOn }: Switch) =>
        !startsOn && chosen[id] === undefined && began[id] === undefined;
      if (!switches().some(isOpen)) return;
      const inUse = await used().catch(() => undefined);
      if (!inUse) return;
      const isTouched = Object.keys(chosen).length > 0;
      const answers = switches()
        .filter(isOpen)
        .map(({ id }) => [id, isTouched || inUse.includes(id)] as const);
      began = { ...began, ...Object.fromEntries(answers) };
      store.setItem(BEGAN, JSON.stringify(began));
    },
  };
};
