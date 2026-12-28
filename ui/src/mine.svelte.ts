import type { Deck } from './deck';
import { keptName } from './ready';
import type { Sampling } from './sampling.svelte';
import type { Dressed } from './types/Dressed';
import type { KeptSound } from './types/KeptSound';

/** What kept sounds have to know about the rest. The first ones say how it is now. */
type Around = {
  readonly deck: Pick<Deck, 'keepSound' | 'keptSounds' | 'useSound' | 'nameSound' | 'throwSound'>;
  readonly selected: () => number;
  /** What the chosen part is called. */
  readonly name: () => string | undefined;
  /** The kept sound that the chosen part plays. */
  readonly playing: () => KeptSound | undefined;
  readonly doing: Sampling['doing'];
  readonly say: (message: string) => void;
  readonly wear: (dressed: Dressed) => void;
  /** The part that it was kept from is called after this sound from now on. */
  readonly onkept: (kept: KeptSound, part: number) => void;
};
/** A name that somebody gives: to what a part plays, or to one that is there. Another pad can be hit meanwhile. */
type Naming = { readonly name: string } & (
  | { readonly isNew: true; readonly part: number }
  | { readonly isNew: false; readonly id: number }
);

/** Sounds that somebody changed and kept, for every song. */
export const createMine = (around: Around) => {
  const { deck, selected, name, playing, doing, say, wear, onkept } = around;
  let list = $state.raw<readonly KeptSound[]>([]);
  /** One that was touched but can't be used, so that nothing plays it. */
  let pointed = $state<number | undefined>();
  let naming = $state.raw<Naming | undefined>();
  /** The one that somebody may want to throw away. */
  let asked = $state<number | undefined>();
  const chosen = $derived(list.find(({ id }) => id === pointed) ?? playing());
  const isAsking = $derived(asked !== undefined && asked === chosen?.id);

  const look = async () => {
    list = await deck.keptSounds();
  };
  /** After something that worked. That the list can't be read is said when a page opens. */
  const lookAgain = () => look().catch(() => undefined);
  const forget = () => {
    pointed = undefined;
    naming = undefined;
    asked = undefined;
  };

  return {
    look,
    get list() {
      return list;
    },
    /** The one that Rename and Throw away are for. */
    get chosen() {
      return chosen;
    },
    get naming() {
      return naming;
    },
    get isAsking() {
      return isAsking;
    },
    /** When another sound is picked or another page opens. */
    forget,
    /** Shows one that can't be used, without playing it. */
    pointAt: (id: number) => {
      forget();
      pointed = id;
    },
    use: (id: number, part: number) =>
      doing('Not used', async () => {
        wear(await deck.useSound(id, part));
      }),
    beginKeeping: () => {
      naming = { isNew: true, part: selected(), name: name() ?? '' };
    },
    beginRenaming: () => {
      if (chosen) naming = { isNew: false, id: chosen.id, name: chosen.name };
    },
    endNaming: () => {
      naming = undefined;
    },
    /** Takes the name that somebody typed. */
    take: async (next: string) => {
      const given = naming;
      naming = undefined;
      if (!given) return;
      if (given.isNew)
        await doing('Not kept', async () => {
          const kept = await deck.keepSound(given.part, next);
          await lookAgain();
          pointed = undefined;
          onkept(kept, given.part);
          say(`Kept as ${kept.name}. It is in My sounds in every song`);
        });
      else
        await doing('Not renamed', async () => {
          const { name: now } = await deck.nameSound(given.id, next);
          await lookAgain();
          say(`It is called ${now} now`);
        });
    },
    ask: () => {
      asked = isAsking ? undefined : chosen?.id;
    },
    /** Throws the chosen one away, but only after the question. */
    throwAway: async () => {
      const old = chosen;
      if (!old || !isAsking) return;
      asked = undefined;
      await doing('Not thrown away', async () => {
        await deck.throwSound(old.id);
        await lookAgain();
        pointed = undefined;
        say(`${keptName(old)} is thrown away. Songs that have it keep it`);
      });
    },
  };
};

export type Mine = ReturnType<typeof createMine>;
