import { timesText } from './arranging';
import { beatOf } from './hits';
import type { Cursor } from './cursor';
import { chosenAt, listSlider, type Slider } from './dials';
import type { Listed } from './listing';
import { noteSliders, turnedBy, turnedTo } from './note-knobs';
import { inRange, noteName } from './notes';
import type { Span } from './types/Span';
import type { SpanChange } from './types/SpanChange';

const NO_NOTES = 'There are no notes in these lines';
const NOTHING_NEW = 'Nothing new fits here';
const OFTEN = 16;
const EVERY = Array.from({ length: OFTEN }, (_, at) => String(at + 1));
const LOWEST_KNOB = 1;
const LOUDEST_KNOB = 2;
const EVERY_KNOB = 3;
const TURNS = { [LOWEST_KNOB]: 'note', [LOUDEST_KNOB]: 'loudness' } as const;
type Turn = (typeof TURNS)[keyof typeof TURNS];

type Picked = Span & { readonly isHere: () => boolean };

const notesText = (count: number) => `${String(count)} ${count === 1 ? 'note' : 'notes'}`;

/** Copies and changes many lines at once: from where it began to where somebody is now. */
export const createPicking = (cursor: Cursor, canFill: boolean) => {
  const { tape, say, inTurn } = cursor;
  let began = $state<number | null>(null);
  let every = $state(4);
  /** How many notes were copied, and how long that was. */
  let clip = $state.raw({ count: 0, ticks: 0 });

  const ends = $derived.by(() => {
    const { step } = cursor.spot();
    const from = began ?? step;
    return { first: Math.min(from, step), last: Math.max(from, step) };
  });
  const has = (step: number) => began !== null && step >= ends.first && step <= ends.last;
  const picked = $derived(
    cursor.rows().flatMap(({ step, played }) => (played && has(step) ? [played] : [])),
  );
  /** The lowest note and the loudest one, as if they were one note. */
  const edge = $derived.by((): Listed | undefined => {
    if (picked.length === 0) return undefined;
    const loud = picked.flatMap(({ loudness }) => (loudness === undefined ? [] : [loudness]));
    return {
      note: Math.min(...picked.map(({ note }) => note)),
      ...(loud.length > 0 ? { loudness: Math.max(...loud) } : {}),
    };
  });
  const span = () => {
    const ticks = cursor.ticks();
    const { first, last } = ends;
    return { track: cursor.shown(), from: first * ticks, to: (last + 1) * ticks };
  };
  const countAll = () => {
    const shown = cursor.shown();
    return shown.kind === 'layer'
      ? (tape.song.layers[shown.layer]?.notes.length ?? 0)
      : beatOf(tape.song, shown.part).length;
  };
  /** Does it, and says how many notes there are more than before. */
  const more = async (act: () => Promise<unknown>) => {
    const before = countAll();
    await act();
    return countAll() - before;
  };
  const change = (how: SpanChange) => tape.edit({ kind: 'notes', how });
  const whenFree = <Result>(act: () => Promise<Result>) =>
    inTurn(() => (cursor.isBusy() ? undefined : act()));

  const close = () => {
    began = null;
  };
  /** Keeps the notes to put them somewhere else. Says whether there were any. */
  const keep = async (mine: Span) => {
    const count = await tape.copy(mine);
    if (count === 0) {
      say(NO_NOTES);
      return false;
    }
    clip = { count, ticks: mine.to - mine.from };
    return true;
  };
  /** Goes back to the first line, unless somebody went to another one before the deck was done. */
  const finish = ({ from, isHere }: Picked, message: string) => {
    close();
    if (isHere()) cursor.place(from / cursor.ticks());
    say(message);
    return true;
  };
  /** What is picked at this moment, however long the deck needs for it. */
  const now = (): Picked => ({ ...span(), isHere: cursor.mark() });
  const copy = async ({ isHere, ...mine }: Picked) => {
    if (!(await keep(mine))) return false;
    return finish({ ...mine, isHere }, `Copied ${notesText(clip.count)}. Paste puts them in`);
  };
  const cut = async ({ isHere, ...mine }: Picked) => {
    if (!(await keep(mine))) return false;
    if (!(await change({ kind: 'takeAway', span: mine }))) return false;
    return finish({ ...mine, isHere }, `Cut ${notesText(clip.count)}. Paste puts them in`);
  };
  const pastedText = (count: number) => {
    if (count === 0) return NOTHING_NEW;
    return count === clip.count
      ? `Pasted ${notesText(count)}. Undo takes them away`
      : `Pasted ${String(count)} of ${String(clip.count)}. The rest does not fit`;
  };
  /** Goes on behind what was pasted, so that it can be pasted again, unless somebody went elsewhere meanwhile. */
  const paste = async () => {
    if (clip.count === 0) {
      say('Copy some lines first, with Pick lines');
      return;
    }
    const at = cursor.spot().step * cursor.ticks();
    const isHere = cursor.mark();
    const count = await more(() => tape.paste(cursor.shown(), at));
    const next = Math.ceil((at + clip.ticks) / cursor.ticks());
    if (count > 0 && next < cursor.count() && isHere()) cursor.place(next);
    say(pastedText(count));
  };
  const fill = async () => {
    const { part, note } = cursor.adding();
    const ticks = cursor.ticks();
    const count = await more(() =>
      change({ kind: 'fill', span: span(), every: every * ticks, length: ticks, part, note }),
    );
    say(count > 0 ? `Added ${noteName(note)} ${timesText(count)}` : NOTHING_NEW);
  };
  /** Turns all notes as far as the lowest or the loudest one has to go. */
  const turn = (what: Turn, next: (edge: Listed) => number | undefined) =>
    whenFree(async () => {
      const before = edge;
      const wanted = before && next(before);
      const now = before?.[what];
      if (wanted === undefined || now === undefined || wanted === now) return;
      const by = wanted - now;
      const mine = span();
      await change(
        what === 'note' ? { kind: 'higher', span: mine, by } : { kind: 'louder', span: mine, by },
      );
      if (edge?.[what] === now) say('One of these notes can go no further');
    });
  const fillEvery = (next: number) => {
    every = inRange(next, 1, OFTEN);
  };

  const dials = $derived.by((): readonly Slider[] => {
    const [note, loudness] = edge ? noteSliders(edge, LOWEST_KNOB, 1) : [];
    return [
      ...(note ? [{ ...note, name: 'Lowest' }] : []),
      ...(loudness ? [{ ...loudness, name: 'Loudest' }] : []),
      ...(canFill ? [listSlider({ name: 'Every', knob: EVERY_KNOB }, EVERY, every - 1)] : []),
    ];
  });
  const isTurn = (knob: number): knob is keyof typeof TURNS => Object.hasOwn(TURNS, knob);

  return {
    get isOpen() {
      return began !== null;
    },
    open: () => {
      began = cursor.spot().step;
      say('Go to the last line you want');
    },
    close,
    has,
    get edge() {
      return edge;
    },
    /** From the first line to the last one. */
    all: () => {
      began = 0;
      cursor.place(cursor.count() - 1);
    },
    /** Give whether there was something to copy. */
    copy: () => {
      const mine = now();
      return whenFree(() => copy(mine));
    },
    cut: () => {
      const mine = now();
      return whenFree(() => cut(mine));
    },
    paste: () => whenFree(paste),
    get every() {
      return every;
    },
    fillFurther: (more: number) => {
      fillEvery(every + more);
    },
    fill: () => whenFree(fill),
    nudge: (what: Turn, clicks: number) => turn(what, (now) => turnedBy(now, what, clicks, 1)),
    dials: () => dials,
    turnBy: (knob: number, clicks: number) => {
      if (isTurn(knob)) void turn(TURNS[knob], (now) => turnedBy(now, TURNS[knob], clicks, 1));
      if (canFill && knob === EVERY_KNOB) fillEvery(every + clicks);
    },
    turnTo: (knob: number, value: number) => {
      if (isTurn(knob)) void turn(TURNS[knob], (now) => turnedTo(now, TURNS[knob], value, 1));
      if (canFill && knob === EVERY_KNOB)
        fillEvery(chosenAt(listSlider({ name: '', knob }, EVERY, 0).choices, value) + 1);
    },
  };
};
