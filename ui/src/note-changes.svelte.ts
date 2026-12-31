import type { Cursor } from './cursor';
import { beatOf, hitAt, moveHit } from './hits';
import {
  isSameShown,
  type Listed,
  type Row,
  rowAt,
  type Shown,
  type Spot,
  straight,
} from './listing';
import type { Turned } from './note-knobs';
import { noteName } from './notes';
import type { NoteChange } from './types/NoteChange';

type Around = {
  readonly cursor: Cursor;
  readonly bars: () => number;
  readonly spot: () => Spot;
  readonly goTo: (spot: Spot) => void;
  readonly hold: () => void;
};

export const changeOf = (
  shown: Shown,
  { step, ticks, played }: Row,
  what: Turned,
  value: number,
): NoteChange => {
  if (shown.kind === 'beat') return hitAt(shown.part, played?.at ?? step * ticks, value);
  const place = { layer: shown.layer, index: played?.index ?? 0 };
  if (what === 'note') return { kind: 'pitch', ...place, note: value };
  return what === 'loudness'
    ? { kind: 'loudness', ...place, loudness: value }
    : { kind: 'length', ...place, length: Math.round(value * ticks) };
};

export const createNoteChanges = ({ cursor, bars, spot, goTo, hold }: Around) => {
  const { tape, say, shown, rows, ticks } = cursor;
  const movedTo = new WeakMap<Spot, Spot>();
  const whereNow = (from: Spot): Spot => {
    const to = movedTo.get(from);
    return to ? whereNow(to) : from;
  };
  const change = (how: NoteChange) => tape.edit({ kind: 'note', how });

  /** Quick turns all count, and a note is never added twice. */
  const onLine = (act: (row: Row, from: Spot) => unknown) => {
    // Before its turn comes, somebody can go to another line, and the note can move.
    const [before, of] = [spot(), shown()];
    return cursor.inTurn(() => {
      hold();
      const from = whereNow(before);
      const mine = rows()[rowAt(rows(), from)];
      if (cursor.isClosed() || !mine || !isSameShown(of, shown())) return undefined;
      return tape.isBusy() ? undefined : act(mine, from);
    });
  };

  const addingAt = (step: number): NoteChange => {
    const { part, note } = cursor.adding();
    const [on, length] = [shown(), ticks()];
    const at = step * length;
    return on.kind === 'beat'
      ? hitAt(on.part, at, note)
      : { kind: 'add', layer: on.layer, at, length, part, note };
  };
  const add = async ({ step }: Row) => {
    const { note } = cursor.adding();
    const isIt = (one: Row) => one.step === step && one.played?.note === note;
    if (rows().some(isIt)) {
      say(`${noteName(note)} is here. Play another key`);
      return;
    }
    const isHere = cursor.mark();
    await change(addingAt(step));
    const added = rows().findLast(isIt);
    if (added && isHere()) goTo({ step, nth: added.nth });
    say(`Added ${noteName(note)}. Undo takes it away`);
  };
  const takeOut = async ({ step }: Row, { index = 0, at = step * ticks() }: Listed) => {
    const on = shown();
    const isDone = await (on.kind === 'beat'
      ? tape.edit(hitAt(on.part, at, null))
      : change({ kind: 'remove', layer: on.layer, index }));
    if (isDone) say('Taken out. Undo brings it back');
  };
  const turn = (what: Turned, next: (played: Listed) => number | undefined) =>
    onLine((mine) => {
      const { played } = mine;
      const value = played && next(played);
      const isNew = value !== undefined && value !== played?.[what];
      return isNew ? change(changeOf(shown(), mine, what, value)) : undefined;
    });

  const follow = async (from: Spot, how: NoteChange, isIt: (row: Row) => boolean) => {
    if (!(await change(how))) return;
    const moved = rows().find(isIt);
    if (!moved) return;
    const to = { step: moved.step, nth: moved.nth };
    movedTo.set(from, to);
    if (spot() === from) goTo(to);
  };
  const moveInBeat = (part: number, from: Spot, [at, to]: readonly [number, number]) => {
    if (beatOf(tape.song, part).some((one) => one.at === to)) {
      say(`Step ${String(Math.floor(to / ticks()) + 1)} has a note already`);
      return undefined;
    }
    return follow(from, moveHit(part, at, to), ({ played }) => played?.at === to);
  };
  const moveTo = (from: Spot, to: number, { index = 0, at = 0 }: Listed) => {
    const on = shown();
    if (on.kind === 'beat') return moveInBeat(on.part, from, [at, to]);
    const how = { kind: 'move', layer: on.layer, index, at: to } as const;
    return follow(from, how, (one) => one.played?.index === index);
  };

  return {
    change,
    onLine,
    turn,
    add: () => onLine(add),
    toggle: () => onLine((mine) => (mine.played ? takeOut(mine, mine.played) : add(mine))),
    move: (by: number) =>
      onLine(({ step, played }, from) => {
        const to = step + by;
        if (!played || to < 0 || to >= cursor.count()) return undefined;
        return moveTo(from, (played.at ?? 0) + by * ticks(), played);
      }),
    straighten: () =>
      onLine(({ played }, from) => {
        if (!played?.late || played.at === undefined) return undefined;
        return moveTo(from, straight(played.at, bars(), ticks()), played);
      }),
  };
};
