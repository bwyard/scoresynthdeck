import { listKnobs } from './dials';
import { createTurns } from './turns';
import type { Tape } from './tape.svelte';
import type { Arrange } from './types/Arrange';
import type { Place } from './types/Place';
import type { SectionName } from './types/SectionName';
import type { Song } from './types/Song';

const NAMES: Readonly<Record<SectionName, true>> = {
  Intro: true,
  Verse: true,
  Chorus: true,
  Bridge: true,
  Solo: true,
  Break: true,
  End: true,
};
const isName = (name: string): name is SectionName => Object.hasOwn(NAMES, name);
const ALL_NAMES: readonly SectionName[] = Object.keys(NAMES).filter(isName);
const NO_NAME = 'No name';
/** What the open part can be called. */
export const NAME_CHOICES = [NO_NAME, ...ALL_NAMES].map((name) => ({ name }));
export const MOST_TIMES = 16;
const MOST_PARTS = 16;
const MOST_PLACES = 64;
const TIMES = Array.from({ length: MOST_TIMES }, (_, at) => String(at + 1));

/** One loop is a song with one place in it. */
export const orderOf = ({ order }: Song): readonly Place[] =>
  order.length ? order : [{ id: 0, section: 0, times: 1 }];

export const titleOf = (song: Song, section: number) => song.sections[section]?.title ?? '';

/** A place of the song in a few words, such as "Verse" and "2 times". */
export const timesText = (times: number) => (times === 1 ? 'once' : `${String(times)} times`);

/** The place somebody works at. It is one that plays the open part, also after an undo. */
export const placeAt = (song: Song, wanted: number) => {
  const order = orderOf(song);
  const isOpen = ({ section }: Place) => section === song.open;
  const place = order[wanted];
  return place && isOpen(place) ? wanted : Math.max(order.findIndex(isOpen), 0);
};

/** What `createArranging` keeps: the place that was chosen last. */
type Around = {
  readonly tape: Pick<Tape, 'song' | 'arrange'>;
  readonly chosen: () => number;
  readonly choose: (place: number) => void;
};

/** Puts the parts of a song in order, on the screen or with the knobs. */
export const createArranging = ({ tape, chosen, choose }: Around) => {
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
  const moveTo = (to: number) => change({ kind: 'move', from: at(), to }, to);
  const setTimes = (times: number) => change({ kind: 'times', place: at(), times });
  const numbers = () => order().map((_, place) => String(place + 1));
  const knobs = listKnobs(() => [
    {
      name: 'Part',
      choices: order().map(({ section }) => titleOf(tape.song, section)),
      at: at(),
      choose: pick,
    },
    { name: 'Place', choices: numbers(), at: at(), choose: moveTo },
    { name: 'Times', choices: TIMES, at: now().times - 1, choose: (times) => setTimes(times + 1) },
  ]);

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
    /** Which of `NAME_CHOICES` the open part has. */
    get name() {
      const name = tape.song.sections[tape.song.open]?.name;
      return name ? ALL_NAMES.indexOf(name) + 1 : 0;
    },
    get canCopy() {
      return tape.song.sections.length < MOST_PARTS && order().length < MOST_PLACES;
    },
    get canRepeat() {
      return order().length < MOST_PLACES;
    },
    setName: (choice: number) =>
      inTurn(() => change({ kind: 'name', name: ALL_NAMES[choice - 1] ?? null })),
    pick: (place: number) => inTurn(() => pick(place)),
    /** After the last one comes the first. */
    pickNext: () => inTurn(() => pick((at() + 1) % order().length)),
    moveBy: (by: number) => inTurn(() => moveTo(at() + by)),
    timesBy: (by: number) => inTurn(() => setTimes(now().times + by)),
    copy: () => inTurn(() => change({ kind: 'copy' }, order().length)),
    again: () => inTurn(() => change({ kind: 'again', section: now().section }, order().length)),
    remove: () => inTurn(() => change({ kind: 'remove', place: at() }, Math.max(at() - 1, 0))),
  };
};
