import { vi } from 'vitest';
import type { Deck, News } from '../deck';
import type { Dressed } from '../types/Dressed';
import type { Everything } from '../types/Everything';
import type { Show } from '../types/Show';

type Around = {
  readonly tell: <Name extends keyof News>(name: Name, news: News[Name]) => void;
  readonly whyLocked: () => string | undefined;
  /** Goes on live with this song. */
  readonly open: (name: string) => Everything;
  readonly end: () => Dressed;
  readonly isChanged: () => boolean;
  /** Gives the song this speed. */
  readonly setTempo: (tempo: number) => void;
};

const NO_SHOW = 'there is no show now';
const SHOW = 'a show is on. End it first in Settings, Songs for a show';
const no = (why: string) => Promise.reject(new Error(why));

/** The part of the pretend deck that plays one song after the other. */
export const createFakeShow = ({ tell, whyLocked, open, end, isChanged, setTempo }: Around) => {
  let show: Show = {
    songs: [],
    byItself: true,
    at: null,
    next: null,
    isReady: false,
    isWaiting: false,
    problem: null,
  };
  let changed = 0;
  let taps: readonly number[] = [];
  const isOn = () => show.at !== null;
  const become = (next: Partial<Show>) => {
    show = { ...show, ...next };
    if (isOn()) tell('show', show);
  };
  const goTo = (at: number) => {
    const isMore = at + 1 < show.songs.length;
    become({ at, next: isMore ? at + 1 : null, isReady: isMore, isWaiting: false });
  };

  return {
    /** Why another song can't come. */
    whyShow: () => (isOn() ? SHOW : undefined),
    calls: {
      show: vi.fn<Deck['show']>(() => Promise.resolve(show)),
      arrangeShow: vi.fn<Deck['arrangeShow']>((names, byItself) => {
        const isOther = names.join() !== show.songs.map(({ name }) => name).join();
        const why = isOther ? (whyLocked() ?? (isOn() ? SHOW : undefined)) : undefined;
        if (why) return no(why);
        const songs = names.map(
          (name) =>
            show.songs.find((song) => song.name === name) ?? { name, wrong: null, isOut: false },
        );
        become({ songs, byItself });
        return Promise.resolve(show);
      }),
      beginShow: vi.fn<Deck['beginShow']>((at) => {
        const song = show.songs[at];
        if (!song) return no('there is no song in the list that can be opened');
        changed = 0;
        const all = open(song.name);
        goTo(at);
        return Promise.resolve(all);
      }),
      showNext: vi.fn<Deck['showNext']>((next) => {
        if (!isOn()) return no(NO_SHOW);
        become({ next, isReady: false });
        return Promise.resolve(null);
      }),
      nextSong: vi.fn<Deck['nextSong']>((isWaiting) => {
        if (!isOn()) return no(NO_SHOW);
        become({ isWaiting });
        return Promise.resolve(null);
      }),
      changedInShow: vi.fn<Deck['changedInShow']>(() =>
        Promise.resolve(changed + Number(isChanged())),
      ),
      endShow: vi.fn<Deck['endShow']>(() => {
        const why = whyLocked() ?? (isOn() ? undefined : NO_SHOW);
        if (why) return no(why);
        show = { ...show, at: null, next: null, isReady: false, isWaiting: false };
        tell('show', show);
        return Promise.resolve(end());
      }),
      tap: vi.fn<Deck['tap']>((at) => {
        taps = [...taps, at];
        const count = taps.length;
        const tempo = count < 4 ? null : ((count - 1) * 60) / (at - (taps[0] ?? at));
        if (tempo !== null) setTempo(tempo);
        tell('tapped', { count, tempo });
      }),
      pushSpeed: vi.fn<Deck['pushSpeed']>(),
    },
    /** Says something of the show that the real deck finds out by itself. */
    become,
    /** What the deck does where a song ends. */
    nextSongBegins: () => {
      const { next } = show;
      const song = next === null ? undefined : show.songs[next];
      if (next === null || !song) return;
      changed += Number(isChanged());
      open(song.name);
      tell('changed', song.name);
      goTo(next);
    },
  };
};
