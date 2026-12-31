import { type Beaten, beatSteps, notesIn, stepText } from './hits';
import { aboutRow, type Row as Level } from './layering.svelte';
import { ALWAYS, closedText, hiddenText, type Shown, USUAL } from './listing';
import { noteName } from './notes';
import { isTune, roundOf, STEP_TICKS, STEPS, TICKS_IN_BAR } from './song';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
import type { Song } from './types/Song';

/** One of the 16 steps of a row. */
export type Cell = {
  /** Which one of the bar it is, from 0 on. */
  readonly step: number;
  /** Where its notes are in the row itself, in ticks. A short layer has the same ones in every bar. */
  readonly at: number;
  readonly isOn: boolean;
  readonly isSometimes: boolean;
  /** Its note, or the lowest one, where that says something. */
  readonly mark: string;
  /** How many more there are before the next step. */
  readonly after: number;
  /** Whether nothing is right on the step, only after it. */
  readonly isLate: boolean;
  /** All of that for who can't see it. */
  readonly text: string;
};
/** One sound of a part. */
export type Line = {
  readonly of: Shown;
  readonly name: string;
  /** What is special about it, in a few words. */
  readonly about: string;
  /** What it is, when it has no notes to put in or take out. */
  readonly closed?: string | undefined;
  readonly cells: readonly Cell[];
};

const perStep = <Made>(make: (step: number) => Made) =>
  Array.from({ length: STEPS }, (_, step) => make(step));

/** A pad that plays more than its own note has a tune, and then its notes have names. */
export const beatCells = (beat: readonly Beaten[], own: number | undefined): readonly Cell[] => {
  const isNamed = isTune(notesIn(beat), own);
  return beatSteps(beat, STEP_TICKS).map(({ step, at, note, chance, after }) => ({
    step,
    at,
    isOn: note !== null,
    isSometimes: chance !== undefined,
    mark: note !== null && isNamed ? noteName(note) : '',
    after,
    isLate: false,
    text: stepText({ chance, after }),
  }));
};

/** Everything that begins on a step or before the next one. */
export const notesOn = (notes: readonly Note[], at: number) =>
  notes.filter((note) => note.at >= at && note.at < at + STEP_TICKS);

const lateText = (late: number) => (late > 0 ? `${String(late)} between the steps` : undefined);
const layerCell = (notes: readonly Note[], at: number): Omit<Cell, 'step'> => {
  const here = notesOn(notes, at);
  const late = here.filter((note) => note.at > at).length;
  const rare = here.some(({ chance }) => chance < ALWAYS);
  const words = [
    ...here.map(({ note }) => noteName(note)),
    lateText(late),
    rare ? 'does not always play' : undefined,
  ];
  return {
    at,
    isOn: here.length > 0,
    isSometimes: rare,
    mark: here.length > 0 ? noteName(Math.min(...here.map(({ note }) => note))) : '',
    after: Math.max(here.length - 1, 0),
    isLate: late > 0 && late === here.length,
    text: words.flatMap((word) => (word === undefined ? [] : [`, ${word}`])).join(''),
  };
};
/** The steps of one bar of the part. A layer that is shorter begins again by then. */
export const layerCells = (
  layer: Pick<Layer, 'notes' | 'bars'>,
  song: Pick<Song, 'bars'>,
  bar: number,
): readonly Cell[] => {
  const from = (bar % roundOf(layer, song)) * TICKS_IN_BAR;
  return perStep((step) => ({ step, ...layerCell(layer.notes, from + step * STEP_TICKS) }));
};

/** The note that comes before this moment. The loop goes round, so before the first one is the last one. */
export const noteBefore = (notes: readonly Note[], at: number) => {
  const inTime = notes
    .map((note, index) => ({ note, index }))
    .toSorted((one, other) => one.note.at - other.note.at);
  return inTime.findLast(({ note }) => note.at < at) ?? inTime.at(-1);
};

/** Whether it only waits for notes. */
export const isEmptyLayer = (layer: Layer) =>
  layer.notes.length === 0 && closedText(layer) === undefined;

/** What there is to say about a layer, for under its name. */
export const aboutLayer = (level: Level, layer: Layer, song: Pick<Song, 'bars'>) => {
  const hidden = closedText(layer) === undefined ? hiddenText(layer, roundOf(layer, song)) : USUAL;
  return [level.muted ? 'off' : '', aboutRow(level), hidden === USUAL ? '' : hidden]
    .filter(Boolean)
    .join(', ');
};

/** Two rows with the same name are told apart by the number that the layer has on every page. */
export const withOwnNames = (lines: readonly Line[]): readonly Line[] =>
  lines.map((line) => {
    const isTwin = lines.some((other) => other !== line && other.name === line.name);
    return line.of.kind === 'layer' && isTwin
      ? { ...line, name: `${String(line.of.layer + 1)} ${line.name}` }
      : line;
  });
