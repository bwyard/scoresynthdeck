import { type Listed, listKnobs } from './dials';
import { endingList, endingName, endingText } from './ending';
import { barsText } from './song';
import { createTurns } from './turns';
import type { Tape } from './tape.svelte';
import type { Arrange } from './types/Arrange';
import type { Place } from './types/Place';
import type { SectionName } from './types/SectionName';
import type { Song } from './types/Song';

/** The names that are there to pick. Every other one was typed. */
type ReadyName = Extract<SectionName, string>;
const NAMES: Readonly<Record<ReadyName, true>> = {
  Intro: true,
  Verse: true,
  Chorus: true,
  Bridge: true,
  Solo: true,
  Break: true,
  End: true,
};
const isName = (name: string): name is ReadyName => Object.hasOwn(NAMES, name);
const ALL_NAMES: readonly ReadyName[] = Object.keys(NAMES).filter(isName);
const NO_NAME = 'No name';
/** What the open part can be called. */
export const NAME_CHOICES = [NO_NAME, ...ALL_NAMES].map((name) => ({ name }));
/** As many letters as fit on the button of a part. */
export const LONGEST_NAME = 20;
const ownNameOf = (song: Song) => {
  const name = song.sections[song.open]?.name;
  return typeof name === 'object' ? name?.Own : undefined;
};
export const MOST_TIMES = 16;
const MOST_PARTS = 16;
const MOST_PLACES = 64;
const TIMES = Array.from({ length: MOST_TIMES }, (_, at) => String(at + 1));

/** One loop is a song with one place in it. */
export const orderOf = ({ order }: Song): readonly Place[] =>
  order.length ? order : [{ id: 0, section: 0, times: 1 }];

export const isArranged = ({ order }: Pick<Song, 'order'>) => order.length > 0;

export const titleOf = (song: Song, section: number) => song.sections[section]?.title ?? '';

/** The places that play this part, also those where it is different. */
const familyOf = (song: Song) => {
  const usual = (section: number) => song.sections[section]?.of ?? section;
  return orderOf(song).flatMap(({ section }, place) =>
    usual(section) === usual(song.open) ? [{ place, isHere: section !== usual(section) }] : [],
  );
};
/** Whether the open part is for one place only. */
const isOnlyHere = (song: Song) => (song.sections[song.open]?.of ?? null) !== null;

/** What a change is for now: the open part, and whether that is everywhere or only here. */
export const whereText = (song: Song) => {
  const title = titleOf(song, song.open);
  return familyOf(song).length > 1 && !isOnlyHere(song) ? `${title}, everywhere` : title;
};

/** The same on pages that say nothing of parts while the song is only one loop. */
export const partText = (song: Song) => (song.order.length ? whereText(song) : undefined);

/** Which places a change of the open part is for, in words. */
export const aboutWhere = (song: Song, at: number) => {
  if (isOnlyHere(song)) return `Heard in place ${String(at + 1)} and nowhere else`;
  const family = familyOf(song);
  const other = family.filter(({ isHere }) => isHere).map(({ place }) => String(place + 1));
  const text = `Heard in all ${String(family.length)} places`;
  return other.length ? `${text}. What is different in place ${other.join(', ')} stays` : text;
};

export const timesText = (times: number) => (times === 1 ? 'once' : `${String(times)} times`);

/** What makes a place special, in as few words as there is room for. Most of them need none. */
export const partNote = (song: Song, at: number) => {
  const order = orderOf(song);
  const place = order[at];
  if (!place) return '';
  const { section, times, ending } = place;
  const first = order.findIndex((one) => one.section === section);
  const bars = (one: number) => song.sections[one]?.bars ?? 0;
  const isEqual = order.every((one) => bars(one.section) === bars(section));
  return [
    ...(isEqual ? [] : [barsText(bars(section))]),
    ...(times > 1 ? [timesText(times)] : []),
    ...(first < at ? [`same as ${String(first + 1)}`] : []),
    ...(ending ? [endingName(ending).toLowerCase()] : []),
  ].join(', ');
};

/** A place of the song in a few words. */
export const placeWords = (song: Song, { section, times, ending }: Place, at: number) => {
  const title = titleOf(song, section);
  const often = timesText(times);
  const words = (...all: readonly (string | undefined)[]) =>
    all
      .filter(Boolean)
      .map((text) => text?.toLowerCase())
      .join(', ');
  return {
    title,
    name: `${title}, ${words(
      `place ${String(at + 1)}`,
      often,
      ending ? endingText(ending) : undefined,
    )}`,
  };
};

/** The place somebody works at. It is one that plays the open part, also after an undo. */
export const placeAt = (song: Song, wanted: number) => {
  const order = orderOf(song);
  const isOpen = ({ section }: Place) => section === song.open;
  const place = order[wanted];
  return place && isOpen(place) ? wanted : Math.max(order.findIndex(isOpen), 0);
};

/** What `createArranging` keeps: the place that was chosen last. */
type Around = {
  readonly tape: Pick<
    Tape,
    'song' | 'arrange' | 'playing' | 'plays' | 'place' | 'waiting' | 'next'
  >;
  readonly chosen: () => number;
  readonly choose: (place: number) => void;
  /** Whether the names are open, so that a knob goes through them. */
  readonly isNaming: () => boolean;
};

/** Puts the parts of a song in order, on the screen or with the knobs. */
export const createArranging = ({ tape, chosen, choose, isNaming }: Around) => {
  const order = () => orderOf(tape.song);
  const inTurn = createTurns();
  const at = () => placeAt(tape.song, chosen());
  const now = () => order()[at()] ?? { id: 0, section: 0, times: 1 };
  /** Does it, and goes on at `next` when it was done. */
  const change = async (how: Arrange, next = at()) => {
    if (await tape.arrange(how)) choose(next);
  };

  const pick = (place: number) => {
    const { section } = order()[place] ?? now();
    return change({ kind: 'open', section }, place);
  };
  /** After the last one comes the first. While the song plays, it begins at the next bar. */
  const pickNext = () => {
    const count = order().length;
    if (!tape.playing || count < 2) return pick((at() + 1) % count);
    if (tape.waiting !== null) return tape.next(null);
    const from = tape.plays === 'whole' ? (tape.place ?? at()) : at();
    return tape.next((from + 1) % count);
  };
  const moveTo = (to: number) => change({ kind: 'move', from: at(), to }, to);
  const setTimes = (times: number) => change({ kind: 'times', place: at(), times });
  const bars = () => (tape.song.sections[now().section]?.bars ?? 1) * now().times;
  const numbers = () => order().map((_, place) => String(place + 1));
  const ownName = () => ownNameOf(tape.song);
  const nameNow = () => {
    const name = tape.song.sections[tape.song.open]?.name;
    const ready = ALL_NAMES.findIndex((one) => one === name) + 1;
    return ownName() === undefined ? ready : NAME_CHOICES.length;
  };
  const giveName = (name: SectionName | null) => change({ kind: 'name', name });
  const setName = async (choice: number) => {
    // The last one is the typed name, which the part has already.
    if (choice < NAME_CHOICES.length) await giveName(ALL_NAMES[choice - 1] ?? null);
  };
  const names = (): readonly Listed[] => [
    {
      name: 'Name',
      choices: [...NAME_CHOICES.map(({ name }) => name), ownName() ?? []].flat(),
      at: nameNow(),
      choose: setName,
    },
  ];
  const places = (): readonly Listed[] => [
    {
      name: 'Part',
      choices: order().map(({ section }) => titleOf(tape.song, section)),
      at: at(),
      choose: pick,
    },
    { name: 'Place', choices: numbers(), at: at(), choose: moveTo },
    { name: 'Times', choices: TIMES, at: now().times - 1, choose: (times) => setTimes(times + 1) },
    endingList({
      bars: bars(),
      now: now().ending,
      choose: (ending) => change({ kind: 'ending', place: at(), ending }),
    }),
  ];
  const knobs = listKnobs(() => (isNaming() ? names() : places()));

  return {
    get dials() {
      return knobs.dials;
    },
    turnBy: (knob: number, clicks: number) => inTurn(() => knobs.turnBy(knob, clicks)),
    turnTo: (knob: number, value: number) => inTurn(() => knobs.turnTo(knob, value)),
    /** Where in the order somebody works now. */
    get at() {
      return at();
    },
    get times() {
      return now().times;
    },
    /** Which of `NAME_CHOICES` the open part has. A typed name comes after them. */
    get name() {
      return nameNow();
    },
    /** What somebody typed for the open part. */
    get ownName() {
      return ownName();
    },
    /** Whether the open part is played more than once, so that one place can be different. */
    get hasOthers() {
      return familyOf(tape.song).length > 1;
    },
    get isOnlyHere() {
      return isOnlyHere(tape.song);
    },
    /** One place has to stay the usual one. */
    get canDiffer() {
      return familyOf(tape.song).filter(({ isHere }) => !isHere).length > 1;
    },
    onlyHere: () => inTurn(() => change({ kind: 'here', place: at() })),
    everywhere: () => inTurn(() => change({ kind: 'everywhere' })),
    asElsewhere: () => inTurn(() => change({ kind: 'asElsewhere' })),
    /** Whether there is room for one more part. */
    get canAdd() {
      return (
        tape.song.sections.filter(({ of }) => of === null).length < MOST_PARTS &&
        order().length < MOST_PLACES
      );
    },
    get canRepeat() {
      return order().length < MOST_PLACES;
    },
    setName: (choice: number) => inTurn(() => setName(choice)),
    setOwnName: (name: string) => inTurn(() => giveName({ Own: name })),
    pick: (place: number) => inTurn(() => pick(place)),
    pickNext: () => inTurn(pickNext),
    moveBy: (by: number) => inTurn(() => moveTo(at() + by)),
    timesBy: (by: number) => inTurn(() => setTimes(now().times + by)),
    copy: () => inTurn(() => change({ kind: 'copy' }, order().length)),
    /** An empty part right after this place. */
    add: () => inTurn(() => change({ kind: 'add', place: at() }, at() + 1)),
    again: () => inTurn(() => change({ kind: 'again', section: now().section }, order().length)),
    remove: () => inTurn(() => change({ kind: 'remove', place: at() }, Math.max(at() - 1, 0))),
  };
};
