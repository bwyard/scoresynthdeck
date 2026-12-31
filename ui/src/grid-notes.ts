import { noteBefore, notesOn } from './grid';
import type { GridRows } from './grid-rows.svelte';
import { beatOf } from './hits';
import type { LayerTurns } from './layer-turns';
import type { Shown } from './listing';
import { soundKey } from './mine';
import { MIDDLE_C, noteName } from './notes';
import { PIANO } from './parts';
import { roundOf, STEP_TICKS, TICKS_IN_BAR } from './song';
import type { Tape } from './tape.svelte';
import type { Note } from './types/Note';
import type { Part } from './types/Part';

type Around = {
  readonly tape: Tape;
  readonly rows: GridRows;
  readonly turns: LayerTurns;
  readonly toggleHit: (at: number, part: number) => Promise<boolean>;
  readonly say: (message: string) => void;
};

const TAKEN = 'Taken out. Undo brings it back';
const ADDED = 'Added. Undo takes it away';

export const createGridNotes = ({ tape, rows, turns, toggleHit, say }: Around) => {
  let played: Readonly<Record<string, number>> = {};

  const heard = (part: Part | undefined, note: number) => {
    if (part) played = { ...played, [soundKey(part)]: note };
  };
  const nextIn = (layer: number, at: number) => {
    const own = tape.song.layers[layer];
    const end = roundOf(own, tape.song) * TICKS_IN_BAR;
    const before = own && noteBefore(own.notes, at, end);
    const place = { layer, at, length: STEP_TICKS };
    const voice = rows.voiceOf(layer);
    const last = voice && played[soundKey(voice)];
    return before
      ? ({ kind: 'like', ...place, index: before.index, note: last ?? before.note.note } as const)
      : ({ kind: 'add', ...place, part: PIANO, note: last ?? voice?.note ?? MIDDLE_C } as const);
  };
  const putIn = async (layer: number, at: number) => {
    const how = nextIn(layer, at);
    if (await tape.edit({ kind: 'note', how }))
      say(`Added ${noteName(how.note)}. Undo takes it away`);
  };
  const takeOut = async (layer: number, at: number, here: readonly Note[]) => {
    const span = { track: { kind: 'layer', layer }, from: at, to: at + STEP_TICKS } as const;
    if (!(await tape.edit({ kind: 'notes', how: { kind: 'takeAway', span } }))) return;
    const voice = rows.voiceOf(layer);
    const [first] = here;
    if (first && voice && tape.song.layers[layer]?.notes.length === 0)
      heard(voice, played[soundKey(voice)] ?? first.note);
    say(
      here.length === 1 ? TAKEN : `${String(here.length)} notes taken out. Undo brings them back`,
    );
  };
  const toggleNote = async (layer: number, at: number) => {
    if (tape.isBusy()) return;
    const here = notesOn(tape.song.layers[layer]?.notes ?? [], at);
    await (here.length > 0 ? takeOut(layer, at, here) : putIn(layer, at));
  };
  const toggleBeat = async (part: number, at: number) => {
    const isFilled = beatOf(tape.song, part).some((one) => one.at === at);
    rows.keep(part);
    if (await toggleHit(at, part)) say(isFilled ? TAKEN : ADDED);
  };

  return {
    heard,
    forget: () => {
      played = {};
    },
    toggle: (of: Shown, at: number) =>
      turns.whileThere(() =>
        of.kind === 'beat' ? toggleBeat(of.part, at) : toggleNote(of.layer, at),
      ),
  };
};
