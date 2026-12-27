import type { Deck } from './deck';
import { savedAt } from './song';
import type { Tape } from './tape.svelte';
import type { Dressed } from './types/Dressed';
import type { Everything } from './types/Everything';
import type { Show } from './types/Show';
import type { ShowSong } from './types/ShowSong';

type Around = {
  readonly deck: Pick<
    Deck,
    | 'everything'
    | 'show'
    | 'arrangeShow'
    | 'beginShow'
    | 'showNext'
    | 'nextSong'
    | 'endShow'
    | 'changedInShow'
    | 'checkLeaving'
  >;
  readonly tape: Pick<Tape, 'stop' | 'play' | 'look' | 'goOn' | 'settle' | 'saved'>;
  readonly say: (message: string) => void;
  readonly take: (all: Everything) => void;
  readonly wear: (dressed: Dressed) => void;
  /** Nobody plays live any more. */
  readonly onend: () => void;
};

const NOTHING: Show = {
  songs: [],
  byItself: true,
  at: null,
  next: null,
  isReady: false,
  isWaiting: false,
  problem: null,
};

/** What a song of the list does now, in a few words. */
export const songNote = ({ at, next, isReady, isWaiting }: Show, song: ShowSong, place: number) => {
  if (song.isOut) return `is left out: ${song.wrong ?? ''}`;
  if (place === at) return 'is open now';
  if (place !== next) return song.wrong ?? '';
  if (isWaiting) return 'begins at the next bar';
  return isReady ? 'is next, and ready' : 'is next, and is being read';
};

const countText = (count: number) => (count === 1 ? '1 song' : `${String(count)} songs`);

/** The songs of a show, one after the other. The deck plays them, and here is what the screen shows of it. */
export const createShow = ({ deck, tape, say, take, wear, onend }: Around) => {
  let show = $state.raw<Show>(NOTHING);
  let picked = $state(0);
  let isAdding = $state(false);
  /** How many changed songs somebody is asked about, before the show ends. */
  let asked = $state<number | null>(null);
  const isOn = $derived(show.at !== null);
  const at = $derived(Math.min(picked, Math.max(show.songs.length - 1, 0)));

  const trying = async (failed: string, act: () => Promise<unknown>) => {
    try {
      await act();
    } catch (problem) {
      asked = null;
      say(`${failed}: ${String(problem)}`);
    }
  };
  const arrange = (songs: readonly ShowSong[], byItself = show.byItself) =>
    trying('Not changed', async () => {
      show = await deck.arrangeShow(
        songs.map(({ name }) => name),
        byItself,
      );
    });
  /** One after the other, so that two quick presses do not both begin with the same list. */
  let last: Promise<unknown> = Promise.resolve();
  const inTurn = (act: () => Promise<unknown>) => {
    last = last.then(act);
    return last;
  };
  const move = async (by: number) => {
    const song = show.songs[at];
    const to = at + by;
    if (!song || to < 0 || to >= show.songs.length) return;
    await arrange(show.songs.toSpliced(at, 1).toSpliced(to, 0, song));
    picked = to;
  };

  return {
    get now() {
      return show;
    },
    get isOn() {
      return isOn;
    },
    /** The song that Earlier, Later and Take out are for. */
    get at() {
      return at;
    },
    get isAdding() {
      return isAdding;
    },
    get asked() {
      return asked;
    },
    /** What waits, in words. */
    get waitingText() {
      return show.isWaiting
        ? 'The next song begins at the next bar. Next song again takes it back'
        : undefined;
    },
    /** How it is, for the list of settings. */
    get text() {
      if (show.at !== null)
        return `Song ${String(show.at + 1)} of ${String(show.songs.length)}`;
      return show.songs.length > 0 ? countText(show.songs.length) : 'One after the other';
    },
    look: () =>
      trying('No list', async () => {
        isAdding = false;
        show = await deck.show();
        await tape.look();
        if (show.problem) say(show.problem);
      }),
    shown: (next: Show) => {
      show = next;
    },
    /** A finger on a song. In a show that one comes next. */
    pick: (place: number) => {
      picked = place;
      if (!isOn || place === show.at) return;
      void trying('Not next', () => deck.showNext(place));
    },
    toggleAdding: () => {
      isAdding = !isAdding;
    },
    add: (name: string) =>
      inTurn(async () => {
        const before = show.songs.length;
        await arrange([...show.songs, { name, wrong: null, isOut: false }]);
        if (show.songs.length === before) return;
        picked = before;
        say(`${countText(show.songs.length)} in the show`);
      }),
    earlier: () => inTurn(() => move(-1)),
    later: () => inTurn(() => move(1)),
    takeOut: () => inTurn(() => arrange(show.songs.toSpliced(at, 1))),
    toggleByItself: () => inTurn(() => arrange(show.songs, !show.byItself)),
    /** From the chosen song on. */
    begin: () =>
      trying('No show', async () => {
        await deck.checkLeaving();
        await tape.stop();
        take(await deck.beginShow(at));
        await tape.play('whole');
        say('The show is ready. Nothing you change is saved. Play begins it');
      }),
    /** Lets the next song begin at the next bar, or takes that back. */
    next: () => trying('Not now', () => deck.nextSong(!show.isWaiting)),
    /** Whether to end it is asked at another place on the screen, so that no single touch does it. */
    askToEnd: () =>
      trying('The show goes on', async () => {
        asked = await deck.changedInShow();
      }),
    stay: () => {
      asked = null;
    },
    end: (keeps: boolean) =>
      trying('The show goes on', async () => {
        wear(await deck.endShow(keeps));
        asked = null;
        onend();
        await tape.look();
        say(keeps ? 'The changed songs are in Songs, beside the others' : 'The show is over');
      }),
    /** The deck plays the next song already, so the screen comes after it. */
    changed: async (name: string) => {
      tape.goOn();
      take(await deck.everything());
      tape.settle();
      say(`The song of ${savedAt(name)} plays`);
    },
    skipped: ([name, why]: readonly [name: string, why: string]) => {
      say(`The song of ${savedAt(name)} is left out: ${why}`);
    },
  };
};
