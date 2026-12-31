import { type Beaten, beatSteps, notesIn, stepText } from './hits';
import { aboutRow, type Row as Level } from './layering.svelte';
import { inTime, type Shown } from './listing';
import { closedText, hiddenText, USUAL } from './listing-text';
import { ALWAYS } from './chance';
import { noteName } from './notes';
import { isTune, roundOf, STEP_TICKS, STEPS, TICKS_IN_BAR } from './song';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
import type { Song } from './types/Song';

export type Cell = {
  readonly step: number;
  readonly at: number;
  readonly isOn: boolean;
  readonly isSometimes: boolean;
  readonly mark: string;
  readonly after: number;
  readonly isLate: boolean;
  readonly text: string;
};
export type Line = {
  readonly of: Shown;
  readonly name: string;
  readonly about: string;
  readonly closed?: string | undefined;
  readonly cells: readonly Cell[];
};

const perStep = <Made>(make: (step: number) => Made) =>
  Array.from({ length: STEPS }, (_, step) => make(step));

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
export const layerCells = (
  layer: Pick<Layer, 'notes' | 'bars'>,
  song: Pick<Song, 'bars'>,
  bar: number,
): readonly Cell[] => {
  const from = (bar % roundOf(layer, song)) * TICKS_IN_BAR;
  return perStep((step) => ({ step, ...layerCell(layer.notes, from + step * STEP_TICKS) }));
};

/** After the end of a part that is shorter now, nothing is heard. */
export const noteBefore = (notes: readonly Note[], at: number, end: number) => {
  const all = inTime(notes);
  const heard = all.filter(({ note }) => note.at < end);
  return heard.findLast(({ note }) => note.at < at) ?? heard.at(-1) ?? all.at(-1);
};

export const isEmptyLayer = (layer: Layer) =>
  layer.notes.length === 0 && closedText(layer) === undefined;

export const aboutLayer = (level: Level, layer: Layer, song: Pick<Song, 'bars'>) => {
  const hidden = closedText(layer) === undefined ? hiddenText(layer, roundOf(layer, song)) : USUAL;
  return [level.muted ? 'off' : '', aboutRow(level), hidden === USUAL ? '' : hidden]
    .filter(Boolean)
    .join(', ');
};

export const withOwnNames = (lines: readonly Line[]): readonly Line[] =>
  lines.map((line) => {
    const isTwin = lines.some((other) => other !== line && other.name === line.name);
    return line.of.kind === 'layer' && isTwin
      ? { ...line, name: `${String(line.of.layer + 1)} ${line.name}` }
      : line;
  });
