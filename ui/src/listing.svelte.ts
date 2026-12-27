import { chosenAt, listSlider, type Slider } from './dials';
import {
  barOf,
  beatRows,
  closedText,
  hiddenText,
  isWaiting,
  lastStepOf,
  layerRows,
  type Listed,
  noteSliders,
  type Row,
  rowAt,
  type Shown,
  type Spot,
  spotText,
  straight,
  type Turned,
  turnedBy,
  turnedTo,
  TURNS,
} from './listing';
import { inRange, noteName } from './notes';
import { partName } from './parts';
import { layerName, stepInBar, STEP_TICKS, STEPS } from './song';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { NoteChange } from './types/NoteChange';

/** What the list has to know about the rest. All but `say` tell how it is now. */
type Around = {
  readonly tape: Tape;
  readonly selected: () => number;
  readonly parts: () => number;
  readonly name: (part: number) => string;
  /** The note that a part adds. */
  readonly noteFor: (part: number) => number;
  readonly hear: (how: NoteChange) => void;
  readonly say: (message: string) => void;
};

const RECORDS = 'Finish the recording first';
const LINE_KNOB = 0;
const FIRST_TURN = 1;

const isSameShown = (one: Shown, other: Shown) =>
  one.kind === 'layer'
    ? other.kind === 'layer' && one.layer === other.layer
    : other.kind === 'beat' && one.part === other.part;

/** The list of steps: which layer it shows, where somebody is in it, and every change of a note. */
export const createListing = ({ tape, selected, parts, name, noteFor, hear, say }: Around) => {
  let wanted = $state.raw<Shown | undefined>();
  let spot = $state.raw<Spot>({ step: 0, nth: 0 });
  /** Whether the list stays where it is while the song plays. It follows again after the next Play. */
  let isHeld = $derived<boolean>(tape.playing && false);

  const layerOf = (shown: Shown) =>
    shown.kind === 'layer' ? tape.song.layers[shown.layer] : undefined;
  const isThere = (shown: Shown | undefined) =>
    shown !== undefined && (shown.kind === 'beat' || layerOf(shown) !== undefined);
  const first = $derived.by((): Shown => {
    const layer = tape.song.layers.findIndex((one) => closedText(one) === undefined);
    return layer < 0 ? { kind: 'beat', part: selected() } : { kind: 'layer', layer };
  });
  const shown = $derived(wanted && isThere(wanted) ? wanted : first);
  const layer = $derived(layerOf(shown));
  const closed = $derived(layer && closedText(layer));
  /** Nothing in an empty layer says yet how it will sound. */
  const about = $derived.by(() => {
    if (!layer) return 'This beat goes round every bar';
    return isWaiting(layer) ? `A note here gets ${name(selected())}` : hiddenText(layer, bars);
  });

  const bars = $derived(tape.song.bars);
  const beat = $derived(shown.kind === 'beat' ? (tape.song.steps[shown.part] ?? []) : []);
  const rows = $derived(layer ? layerRows(layer, bars) : beatRows(beat));
  const at = $derived(rowAt(rows, spot));
  const row = $derived<Row>(rows[at] ?? { step: 0, nth: 0 });

  const choices = $derived.by((): readonly { shown: Shown; name: string }[] => {
    const beats = Array.from({ length: parts() }, (_, part) => part).filter(
      (part) =>
        part === selected() ||
        (shown.kind === 'beat' && part === shown.part) ||
        tape.song.steps[part]?.some((note) => note !== null),
    );
    return [
      ...tape.song.layers.map((one, index) => ({
        shown: { kind: 'layer', layer: index } as const,
        name: `${String(index + 1)} ${layerName(one)}${one.muted ? ' (off)' : ''}`,
      })),
      ...beats.map((part) => ({
        shown: { kind: 'beat', part } as const,
        name: `Beat of ${partName(part)}, ${name(part)}`,
      })),
    ];
  });

  /** The part whose sound a new note gets. */
  const adding = $derived(shown.kind === 'beat' ? shown.part : selected());

  const isRecording = () => tape.recording || tape.listening;
  /** One after the other, so that quick turns all count and a note is never added twice. */
  const inTurn = createTurns();
  const onLine = (act: (row: Row) => unknown) => {
    // A knob can be at another line before it is the turn of this change.
    const [from, of] = [spot, shown];
    return inTurn(() => {
      isHeld = true;
      const mine = rows[rowAt(rows, from)];
      if (closed || !mine || !isSameShown(of, shown)) return undefined;
      if (!isRecording()) return act(mine);
      say(RECORDS);
      return undefined;
    });
  };
  const change = (how: NoteChange) => tape.edit({ kind: 'note', how });

  const add = async ({ step }: Row) => {
    const note = noteFor(adding);
    if (rows.some((one) => one.step === step && one.played?.note === note)) {
      say(`${noteName(note)} is here. Play another key`);
      return;
    }
    const before = spot;
    await change(
      shown.kind === 'beat'
        ? { kind: 'step', part: shown.part, step, note }
        : {
            kind: 'add',
            layer: shown.layer,
            at: step * STEP_TICKS,
            length: STEP_TICKS,
            part: adding,
            note,
          },
    );
    // Goes on with the new note, unless somebody went to another line meanwhile.
    const added = rows.findLast((one) => one.step === step && one.played?.note === note);
    if (added && spot === before) spot = { step, nth: added.nth };
    say(`Added ${noteName(note)}. Undo takes it away`);
  };
  const newLayer = async () => {
    if (isRecording()) {
      say(RECORDS);
      return;
    }
    await tape.edit({ kind: 'newLayer' });
    wanted = { kind: 'layer', layer: tape.song.layers.findIndex(isWaiting) };
    spot = { step: 0, nth: 0 };
    say('Play a key, then press Add');
  };
  const takeAway = async ({ step }: Row, { index = 0 }: Listed) => {
    await (shown.kind === 'beat'
      ? tape.edit({ kind: 'step', part: shown.part, step, note: null })
      : change({ kind: 'remove', layer: shown.layer, index }));
    say('Taken away. Undo brings it back');
  };
  const changeOf = (what: Turned, { step, played }: Row, value: number): NoteChange => {
    if (shown.kind === 'beat') return { kind: 'step', part: shown.part, step, note: value };
    const place = { layer: shown.layer, index: played?.index ?? 0 };
    if (what === 'note') return { kind: 'pitch', ...place, note: value };
    return what === 'loudness'
      ? { kind: 'loudness', ...place, loudness: value }
      : { kind: 'length', ...place, length: Math.round(value * STEP_TICKS) };
  };
  /** Changes the note of this line, unless it already is like that. */
  const turn = (what: Turned, next: (played: Listed) => number | undefined) =>
    onLine((mine) => {
      const { played } = mine;
      const value = played && next(played);
      if (played && value !== undefined && value !== played[what])
        return change(changeOf(what, mine, value));
      return undefined;
    });

  /** Goes along with a note that moved, unless somebody went to another line meanwhile. */
  const follow = async (how: NoteChange, isIt: (row: Row) => boolean) => {
    const before = spot;
    await change(how);
    const moved = rows.find(isIt);
    if (moved && spot === before) spot = { step: moved.step, nth: moved.nth };
  };
  const moveTo = (at: number, { index = 0 }: Listed) => {
    if (shown.kind !== 'layer') return undefined;
    const how = { kind: 'move', layer: shown.layer, index, at } as const;
    return follow(how, (one) => one.played?.index === index);
  };
  const moveStep = (part: number, from: number, to: number) => {
    if (typeof beat[to] === 'number') {
      say(`Step ${String(to + 1)} has a note already`);
      return undefined;
    }
    return follow({ kind: 'moveStep', part, from, to }, ({ step }) => step === to);
  };
  const move = (by: number) =>
    onLine(({ step, played }) => {
      const to = step + by;
      if (!played || to < 0 || to > lastStep) return undefined;
      return shown.kind === 'beat'
        ? moveStep(shown.part, step, to)
        : moveTo((played.at ?? 0) + by * STEP_TICKS, played);
    });
  const straighten = () =>
    onLine(({ played }) => {
      if (!played?.late || played.at === undefined) return undefined;
      return moveTo(straight(played.at, bars), played);
    });

  const goTo = (next: number) => {
    const to = rows[inRange(next, 0, rows.length - 1)];
    if (!to) return;
    isHeld = true;
    if (to === row) return;
    spot = { step: to.step, nth: to.nth };
    // Not in between what plays, and never into a recording.
    if (to.played && !tape.playing && !isRecording()) hear(changeOf('note', to, to.played.note));
  };
  const steps = $derived(bars * STEPS);
  const lastStep = $derived(lastStepOf(rows));
  /** The same step of another bar. */
  const goToBar = (by: number) => {
    const step = row.step + by * STEPS;
    if (step >= 0 && step <= lastStep) goTo(rowAt(rows, { step, nth: 0 }));
  };
  const lineSlider = $derived<Slider>({
    ...listSlider(
      { name: 'Line', knob: LINE_KNOB },
      rows.map((one) =>
        one.played ? `${spotText(one)}: ${noteName(one.played.note)}` : spotText(one),
      ),
      at,
    ),
    text: spotText(row),
    isPlainAlone: true,
  });
  const dials = $derived.by((): readonly Slider[] => {
    if (closed) return [];
    return [lineSlider, ...(row.played ? noteSliders(row.played, FIRST_TURN, steps) : [])];
  });

  return {
    get choices() {
      return choices;
    },
    /** Which of the choices is open. */
    get chosen() {
      return choices.findIndex((choice) => isSameShown(choice.shown, shown));
    },
    /** Opens a layer, or the beat of a sound. */
    show: (next: Shown) => {
      wanted = next;
    },
    /** Why there is nothing to change here, if there is not. */
    get closed() {
      return closed;
    },
    /** One line about what is shown. */
    get about() {
      return about;
    },
    get rows() {
      return rows;
    },
    get at() {
      return at;
    },
    get row() {
      return row;
    },
    /** The bar that somebody is in. */
    get bar() {
      return barOf(row.step);
    },
    /** The note that is added. */
    get adds() {
      return noteName(noteFor(adding));
    },
    /** Whether there can be more than one note on a step, for a chord. */
    get hasChords() {
      return shown.kind === 'layer';
    },
    /** Whether each note has its own loudness and length. In the beat they are all the same. */
    get hasLoudness() {
      return shown.kind === 'layer';
    },
    /** The step that plays now. */
    get now() {
      const { step } = tape;
      if (shown.kind === 'beat') return stepInBar(step);
      return step === null || step < 0 ? null : step;
    },
    get isFollowing() {
      return tape.playing && !isHeld;
    },
    /** Lets the list stay where a finger moves it. */
    hold: () => {
      isHeld = true;
    },
    goTo,
    goToBar,
    get hasBars() {
      return lastStep >= STEPS;
    },
    /** Goes on in a layer without any notes. There is a new one, unless one was waiting already. */
    newLayer: () => inTurn(newLayer),
    /** Adds a note to this step, also when it has one. */
    add: () => onLine(add),
    /** Adds a note to an empty line, or takes the one of this line away. */
    toggle: () => onLine((mine) => (mine.played ? takeAway(mine, mine.played) : add(mine))),
    /** Lets the note of this line begin some steps later, or earlier. */
    move,
    /** Which step a note goes to that is between two, when it is put right on one. */
    get rightStep() {
      const { played } = row;
      return played?.late && played.at !== undefined
        ? (straight(played.at, bars) / STEP_TICKS) % STEPS
        : undefined;
    },
    straighten,
    nudge: (what: Turned, clicks: number) =>
      turn(what, (played) => turnedBy(played, what, clicks, steps)),
    get dials() {
      return dials;
    },
    turnBy: (knob: number, clicks: number) => {
      const what = TURNS[knob - FIRST_TURN];
      if (knob === LINE_KNOB) goTo(at + clicks);
      else if (what) void turn(what, (played) => turnedBy(played, what, clicks, steps));
    },
    turnTo: (knob: number, value: number) => {
      const what = TURNS[knob - FIRST_TURN];
      if (knob === LINE_KNOB) goTo(chosenAt(lineSlider.choices, value));
      else if (what) void turn(what, (played) => turnedTo(played, what, value, steps));
    },
  };
};

export type Listing = ReturnType<typeof createListing>;
