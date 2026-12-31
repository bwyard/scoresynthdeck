import { chosenAt, listSlider, type Slider, sliderOf } from './dials';
import { BEAT, lengthName } from './lengths';
import { inRange, noteName } from './notes';
import { STEP_TICKS, STEPS, TICKS_IN_BAR } from './song';
import type { Beaten } from './hits';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
import type { Track } from './types/Track';

/** What the list shows: one layer, or the beat of one sound. */
export type Shown = Readonly<Track>;

export const isSameShown = (one: Shown, other: Shown) =>
  one.kind === 'layer'
    ? other.kind === 'layer' && one.layer === other.layer
    : other.kind === 'beat' && one.part === other.part;

/** A note in the list. Those of the beat have no loudness and no length of their own. */
export type Listed = {
  readonly note: number;
  /** Which note of the layer it is. */
  readonly index?: number;
  /** When it begins, in ticks. */
  readonly at?: number;
  /** From 0 to 1. */
  readonly loudness?: number;
  /** In steps of the list. */
  readonly length?: number;
  readonly sound?: string;
  /** The pad it is from, or 0 for the piano. */
  readonly part?: number;
  /** How often it plays, in percent. Set when that is not always. */
  readonly chance?: number;
  /** Set when it is between two steps. */
  readonly late?: string;
};
export type Row = {
  readonly step: number;
  /** How long a step of the list is. */
  readonly ticks: number;
  /** Which note of this step it is, when there are more. */
  readonly nth: number;
  readonly played?: Listed;
};
/** Where somebody is in the list. */
export type Spot = Pick<Row, 'step' | 'nth'>;

/** The chance of a note that always plays, in percent. */
export const ALWAYS = 100;
export const chanceText = (chance: number) => `${String(chance)}%`;
/** Only what is not usual is said about a note. */
export const onlySometimes = (chance: number) => (chance === ALWAYS ? {} : { chance });

const NOTES = 128;
const BEATS = 4;
/** How many steps the list can have in a beat. With 3, 6 and 12 they are triplets. */
export const GRIDS: readonly number[] = [1, 2, 3, 4, 6, 8, 12, 16];
/** How the list begins. */
export const FIRST_GRID = GRIDS.indexOf(STEPS / BEATS);
export const ticksOf = (grid: number) => BEAT / (GRIDS[grid] ?? 1);
export const gridText = (grid: number) => lengthName(ticksOf(grid));
/** One click of a knob, for the loudness. */
const LOUDER = 5;
const SHORTEST = 0.5;

/** A note stays under the step it comes after, so that the list is in the order of time. */
export const lateText = (at: number, ticks = STEP_TICKS) => {
  const late = (at % ticks) / ticks;
  if (late === 0) return undefined;
  return late <= 0.5 ? 'a bit late' : 'very late';
};

/** The moment of the nearest step. After the last one that is the first, because the loop goes round. */
export const straight = (at: number, bars: number, ticks = STEP_TICKS) =>
  (Math.floor((at + ticks / 2 - 1) / ticks) * ticks) % (bars * TICKS_IN_BAR);

const listed = (note: Note, index: number, showsSound: boolean, ticks: number): Listed => {
  const late = lateText(note.at, ticks);
  return {
    note: note.note,
    index,
    at: note.at,
    loudness: note.loudness,
    length: note.length / ticks,
    part: note.part,
    ...(showsSound ? { sound: note.sound } : {}),
    ...onlySometimes(note.chance),
    ...(late ? { late } : {}),
  };
};

const rowsFrom = (
  count: number,
  ticks: number,
  on: (step: number) => readonly Listed[],
): readonly Row[] =>
  Array.from({ length: count }, (_, step) => step).flatMap((step): readonly Row[] => {
    const here = on(step);
    return here.length > 0
      ? here.map((played, nth) => ({ step, ticks, nth, played }))
      : [{ step, ticks, nth: 0 }];
  });

export const inTime = (notes: readonly Note[]) =>
  notes
    .map((note, index) => ({ note, index }))
    .toSorted((one, other) => one.note.at - other.note.at);

/** A line for every note of a layer, and one for every step without any. */
export const layerRows = ({ notes, sounds }: Layer, bars: number, ticks = STEP_TICKS) => {
  const all = inTime(notes);
  return rowsFrom((bars * TICKS_IN_BAR) / ticks, ticks, (step) =>
    all
      .filter(({ note }) => Math.floor(note.at / ticks) === step)
      .map(({ note, index }) => listed(note, index, sounds.length > 1, ticks)),
  );
};

export const beatRows = (beat: readonly Beaten[], ticks = STEP_TICKS) =>
  rowsFrom(TICKS_IN_BAR / ticks, ticks, (step) =>
    beat
      .filter(({ at }) => Math.floor(at / ticks) === step)
      .map((one): Listed => {
        const late = lateText(one.at, ticks);
        return { ...one, ...(late ? { late } : {}) };
      }),
  );

export const lastStepOf = (rows: readonly Row[]) => rows.at(-1)?.step ?? 0;

/** Which line somebody is at. When a note is gone, that is the one beside it. */
export const rowAt = (rows: readonly Row[], { step, nth }: Spot) =>
  Math.max(
    rows.findLastIndex((row) => row.step < step || (row.step === step && row.nth <= nth)),
    0,
  );

type When = Pick<Row, 'step' | 'ticks'>;
export const barOf = ({ step, ticks }: When) => Math.floor((step * ticks) / TICKS_IN_BAR) + 1;
/** Which step of its bar it is, from 1 on. */
export const stepInBarOf = ({ step, ticks }: When) => (step % (TICKS_IN_BAR / ticks)) + 1;
export const isBeat = ({ step, ticks }: When) => (step * ticks) % BEAT === 0;
export const spotText = (when: When) =>
  `Bar ${String(barOf(when))}, step ${String(stepInBarOf(when))}`;

/** Whether it plays, while the song is at one of its own steps. Those can be longer or shorter. */
export const isPlaying = ({ step, ticks }: When, now: number | null) => {
  if (now === null || now < 0) return false;
  const from = now * STEP_TICKS;
  const first = Math.ceil(from / ticks) * ticks;
  const at = step * ticks;
  if (first >= from + STEP_TICKS) return at === first - ticks;
  return at >= from && at < from + STEP_TICKS;
};

/** The length in steps, with one number behind the point when it is not a whole one. */
export const lengthText = (length: number) => String(Math.max(Math.round(length * 10) / 10, 0.1));
export const loudnessText = (loudness: number) => String(Math.round(loudness * 100));

/** Everything about a line, for who can't see it. */
export const rowText = (row: Row) => {
  const { played } = row;
  if (!played) return `${spotText(row)}, empty`;
  const { note, loudness, length, chance, sound, late } = played;
  return [
    spotText(row),
    noteName(note),
    loudness === undefined ? undefined : `loudness ${loudnessText(loudness)}`,
    length === undefined ? undefined : `length ${lengthText(length)}`,
    chance === undefined ? undefined : `plays ${chanceText(chance)}`,
    sound,
    late,
  ]
    .filter((text) => text !== undefined)
    .join(', ');
};

/** Why a layer has no lines, if it has none. */
export const closedText = ({ notes, sounds, lines, sweep, voice }: Layer) => {
  if (sweep) return 'This turns a knob. It has no notes to change.';
  if (notes.length > 0 || voice || sounds.length === 0) return undefined;
  return lines.length > 0
    ? 'This is a line of the theremin. You can change it in Theremin, with Draw.'
    : 'This is what the microphone recorded. It has no notes to change.';
};

/** Whether it is a layer that can be heard, but that has nothing in it yet. */
export const isWaiting = ({ muted, notes, sounds, lines, sweep }: Layer) =>
  !muted && !sweep && [notes, sounds, lines].every((all) => all.length === 0);

/** What is in a layer but not in the list. */
export const USUAL = 'OK adds or takes out a note';
export const hiddenText = ({ notes, lines }: Layer, bars: number) => {
  const after = notes.filter(({ at }) => at >= bars * STEPS * STEP_TICKS).length;
  if (after > 0) return `${String(after)} more after the end`;
  if (lines.length > 0) return 'The theremin plays here too';
  return USUAL;
};

/** What a knob can change about a note. */
export type Turned = 'note' | 'loudness' | 'length';

const lengthsUpTo = (steps: number) => [
  SHORTEST,
  ...Array.from({ length: steps }, (_, at) => at + 1),
];
/** The next one in a list that goes up, also from one that is between two of them. */
export const nextIn = (all: readonly number[], now: number, clicks: number) => {
  const at =
    clicks > 0 ? all.findLastIndex((one) => one <= now) : all.findIndex((one) => one >= now);
  const from = at < 0 && clicks < 0 ? all.length : at;
  return all[inRange(from + clicks, 0, all.length - 1)] ?? now;
};
/** To the next round number, so that every loudness can be found again. */
const louder = (loudness: number, clicks: number) => {
  const now = (loudness * 100) / LOUDER;
  const from = clicks > 0 ? Math.floor(now + 1e-3) : Math.ceil(now - 1e-3);
  return inRange((from + clicks) * LOUDER, LOUDER, 100) / 100;
};

/** What a note becomes when a knob is turned by some clicks. Nothing when it has no such thing. */
export const turnedBy = (played: Listed, what: Turned, clicks: number, steps: number) => {
  const now = played[what];
  if (now === undefined) return undefined;
  if (what === 'note') return inRange(now + clicks, 0, NOTES - 1);
  return what === 'loudness' ? louder(now, clicks) : nextIn(lengthsUpTo(steps), now, clicks);
};

const noteNames = Array.from({ length: NOTES }, (_, note) => noteName(note));
/** What the knobs after the first one do to a note, in their order. */
export const TURNS: readonly Turned[] = ['note', 'loudness', 'length'];

type InList = { readonly names: readonly string[]; readonly at: number; readonly text: string };
/** A knob that goes through a list. What is not in it goes in front, with its own `text`. */
export const listedSlider = (
  dial: Pick<Slider, 'name' | 'knob'>,
  { names, at, text }: InList,
): Slider =>
  at < 0
    ? { ...listSlider(dial, [text, ...names], 0), isElsewhere: true }
    : listSlider(dial, names, at);
/** Which one of the list itself this place is. Below 0 it is what goes in front. */
export const ownAt = ({ isElsewhere }: Slider, at: number) => (isElsewhere ? at - 1 : at);

/** A note that was played has a length of its own. */
const lengthSlider = (knob: number, length: number, steps: number) => {
  const all = lengthsUpTo(steps);
  return listedSlider(
    { name: 'Length', knob },
    { names: all.map(String), at: all.indexOf(length), text: lengthText(length) },
  );
};

/** The knobs for a note. `from` is the first of them. */
export const noteSliders = (
  { note, loudness, length }: Listed,
  from: number,
  steps: number,
): readonly Slider[] => [
  listSlider({ name: 'Note', knob: from }, noteNames, note),
  ...(loudness === undefined
    ? []
    : [
        {
          ...sliderOf(
            { name: 'Loudness', ends: ['Soft', 'Loud'], choices: [] },
            from + 1,
            loudness,
          ),
          text: loudnessText(loudness),
        },
      ]),
  ...(length === undefined ? [] : [lengthSlider(from + 2, length, steps)]),
];

/** What a note becomes when a knob is turned to a place, from 0 to 1. */
export const turnedTo = (played: Listed, what: Turned, value: number, steps: number) => {
  if (what === 'loudness') return inRange(value, LOUDER / 100);
  const slider = noteSliders(played, 0, steps)[TURNS.indexOf(what)];
  if (!slider) return undefined;
  const at = chosenAt(slider.choices, value);
  if (what === 'note') return at;
  return lengthsUpTo(steps)[ownAt(slider, at)];
};
