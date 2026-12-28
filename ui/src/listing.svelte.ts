import type { Cursor } from './cursor';
import { chosenAt, listSlider, type Slider } from './dials';
import { createHearing } from './hearing.svelte';
import {
  beatRows,
  closedText,
  FIRST_GRID,
  GRIDS,
  gridText,
  hiddenText,
  isPlaying,
  isSameShown,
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
  stepInBarOf,
  straight,
  ticksOf,
  type Turned,
  turnedBy,
  turnedTo,
  TURNS,
} from './listing';
import { layerName } from './layers';
import { inRange, noteName } from './notes';
import { partName } from './parts';
import { createPicking } from './picking.svelte';
import { roundOf, stepInRound, TICKS_IN_BAR } from './song';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { NoteChange } from './types/NoteChange';
import { createWriting } from './writing.svelte';

/** What the list has to know about the rest. All but `say` tell how it is now. */
type Around = {
  readonly tape: Tape;
  readonly selected: () => number;
  readonly parts: () => number;
  readonly name: (part: number) => string;
  /** The note that a part adds. */
  readonly noteFor: (part: number) => number;
  readonly hear: (how: NoteChange) => void;
  /** The place in the order of the song that somebody works at. */
  readonly place: () => number;
  readonly say: (message: string) => void;
};

const RECORDS = 'Finish the recording first';
const LINE_KNOB = 0;
const FIRST_TURN = 1;
const GO_ON_KNOB = 1;
const GRID_KNOB = 2;
/** What the buttons beside the list are for: one note, everything else, or the lines that are picked. */
type Panel = 'note' | 'more' | 'lines';

/** The list of steps: which layer it shows, where somebody is in it, and every change of a note. */
export const createListing = (around: Around) => {
  const { tape, selected, parts, name, noteFor, hear, say } = around;
  let isMore = $state(false);
  /** How finely a layer is shown. The beat always has the same steps. */
  let wantedGrid = $state(FIRST_GRID);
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

  const grid = $derived(shown.kind === 'beat' ? FIRST_GRID : wantedGrid);
  const ticks = $derived(ticksOf(grid));
  const inBar = $derived(TICKS_IN_BAR / ticks);
  /** A layer can be shorter than its part. */
  const bars = $derived(roundOf(layer, tape.song));
  const beat = $derived(shown.kind === 'beat' ? (tape.song.steps[shown.part] ?? []) : []);
  const rows = $derived.by(() => (layer ? layerRows(layer, bars, ticks) : beatRows(beat)));
  const at = $derived(rowAt(rows, spot));
  const row = $derived<Row>(rows[at] ?? { step: 0, ticks, nth: 0 });

  const choices = $derived.by((): readonly { shown: Shown; name: string }[] => {
    const beats = Array.from({ length: parts() }, (_, part) => part).filter(
      (part) =>
        part === selected() ||
        (shown.kind === 'beat' && part === shown.part) ||
        tape.song.steps[part]?.some((note) => note !== null),
    );
    return [
      ...tape.song.layers.flatMap((one, index) =>
        one.sweep
          ? []
          : [
              {
                shown: { kind: 'layer', layer: index } as const,
                name: `${String(index + 1)} ${layerName(one)}${one.muted ? ' (off)' : ''}`,
              },
            ],
      ),
      ...beats.map((part) => ({
        shown: { kind: 'beat', part } as const,
        name: `Beat of ${partName(part)}, ${name(part)}`,
      })),
    ];
  });

  /** The part whose sound a new note gets. */
  const adding = $derived(shown.kind === 'beat' ? shown.part : selected());

  const isRecording = () => tape.recording || tape.listening;
  const isBusy = () => {
    if (isRecording()) say(RECORDS);
    return isRecording();
  };
  /** One after the other, so that quick turns all count and a note is never added twice. */
  const inTurn = createTurns();
  /** Where the note of a line went. */
  const moves = new WeakMap<Spot, Spot>();
  const whereNow = (from: Spot): Spot => {
    const to = moves.get(from);
    return to ? whereNow(to) : from;
  };
  const onLine = (act: (row: Row, from: Spot) => unknown) => {
    // A knob can be at another line before it is the turn of this change, and the note too.
    const [before, of] = [spot, shown];
    return inTurn(() => {
      isHeld = true;
      const from = whereNow(before);
      const mine = rows[rowAt(rows, from)];
      if (closed || !mine || !isSameShown(of, shown)) return undefined;
      return isBusy() ? undefined : act(mine, from);
    });
  };
  const cursor: Cursor = {
    tape,
    say,
    shown: () => shown,
    show: (next) => {
      wanted = next;
    },
    isClosed: () => closed !== undefined,
    rows: () => rows,
    spot: () => row,
    place: (step) => {
      isHeld = true;
      spot = { step, nth: 0 };
    },
    ticks: () => ticks,
    count: () => lastStepOf(rows) + 1,
    adding: () => ({ part: adding, note: noteFor(adding) }),
    isBusy,
    inTurn,
  };
  const writing = createWriting(cursor);
  const picking = createPicking(cursor);
  const hearing = createHearing(cursor, around.place);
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
            at: step * ticks,
            length: ticks,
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
    if (isBusy()) return;
    await tape.edit({ kind: 'newLayer' });
    wanted = { kind: 'layer', layer: tape.song.layers.findIndex(isWaiting) };
    spot = { step: 0, nth: 0 };
    say('Play a key, then press Add');
  };
  const takeAway = async ({ step }: Row, { index = 0 }: Listed) => {
    const isDone = await (shown.kind === 'beat'
      ? tape.edit({ kind: 'step', part: shown.part, step, note: null })
      : change({ kind: 'remove', layer: shown.layer, index }));
    if (isDone) say('Taken away. Undo brings it back');
  };
  const changeOf = (what: Turned, { step, played }: Row, value: number): NoteChange => {
    if (shown.kind === 'beat') return { kind: 'step', part: shown.part, step, note: value };
    const place = { layer: shown.layer, index: played?.index ?? 0 };
    if (what === 'note') return { kind: 'pitch', ...place, note: value };
    return what === 'loudness'
      ? { kind: 'loudness', ...place, loudness: value }
      : { kind: 'length', ...place, length: Math.round(value * ticks) };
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
  const follow = async (from: Spot, how: NoteChange, isIt: (row: Row) => boolean) => {
    if (!(await change(how))) return;
    const moved = rows.find(isIt);
    if (!moved) return;
    const to = { step: moved.step, nth: moved.nth };
    moves.set(from, to);
    if (spot === from) spot = to;
  };
  const moveTo = (from: Spot, at: number, { index = 0 }: Listed) => {
    if (shown.kind !== 'layer') return undefined;
    const how = { kind: 'move', layer: shown.layer, index, at } as const;
    return follow(from, how, (one) => one.played?.index === index);
  };
  const moveStep = (part: number, from: Spot, [step, to]: readonly [number, number]) => {
    if (typeof beat[to] === 'number') {
      say(`Step ${String(to + 1)} has a note already`);
      return undefined;
    }
    return follow(from, { kind: 'moveStep', part, from: step, to }, (one) => one.step === to);
  };
  const move = (by: number) =>
    onLine(({ step, played }, from) => {
      const to = step + by;
      if (!played || to < 0 || to > lastStep) return undefined;
      return shown.kind === 'beat'
        ? moveStep(shown.part, from, [step, to])
        : moveTo(from, (played.at ?? 0) + by * ticks, played);
    });
  const straighten = () =>
    onLine(({ played }, from) => {
      if (!played?.late || played.at === undefined) return undefined;
      return moveTo(from, straight(played.at, bars, ticks), played);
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
  const steps = $derived(bars * inBar);
  const lastStep = $derived(lastStepOf(rows));
  /** The same step of another bar. */
  const goToBar = (by: number) => {
    const step = row.step + by * inBar;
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
  /** Shows more steps or fewer, and stays at the same moment. No note is changed by it. */
  const setGrid = (next: number) => {
    if (shown.kind === 'beat') {
      say('The beat stays like this. A layer can have other steps');
      return;
    }
    const { step, played } = row;
    const moment = played?.at ?? step * ticks;
    wantedGrid = inRange(next, 0, GRIDS.length - 1);
    const same = rows.find((one) => one.played && one.played.index === played?.index);
    spot = same ?? { step: Math.floor(moment / ticks), nth: 0 };
    say('Every note stays where it is');
  };
  const gridSlider = $derived(
    listSlider(
      { name: 'Steps', knob: GRID_KNOB },
      GRIDS.map((_, at) => gridText(at)),
      grid,
    ),
  );

  const panel = $derived.by((): Panel => {
    if (picking.isOpen) return 'lines';
    return isMore ? 'more' : 'note';
  });
  const turnNote = (knob: number, next: (played: Listed, what: Turned) => number | undefined) => {
    const what = TURNS[knob - FIRST_TURN];
    if (what) void turn(what, (played) => next(played, what));
  };
  /** What the knobs after the first one do, for each kind of buttons beside the list. */
  const knobs: Readonly<
    Record<
      Panel,
      {
        readonly dials: () => readonly Slider[];
        readonly turnBy: (knob: number, clicks: number) => void;
        readonly turnTo: (knob: number, value: number) => void;
      }
    >
  > = {
    note: {
      dials: () => (row.played ? noteSliders(row.played, FIRST_TURN, steps) : []),
      turnBy: (knob, clicks) => {
        turnNote(knob, (played, what) => turnedBy(played, what, clicks, steps));
      },
      turnTo: (knob, value) => {
        turnNote(knob, (played, what) => turnedTo(played, what, value, steps));
      },
    },
    more: {
      dials: () => [writing.slider(GO_ON_KNOB), ...(shown.kind === 'layer' ? [gridSlider] : [])],
      turnBy: (knob, clicks) => {
        if (knob === GO_ON_KNOB) writing.goOnFurther(clicks);
        if (knob === GRID_KNOB) setGrid(grid + clicks);
      },
      turnTo: (knob, value) => {
        if (knob === GO_ON_KNOB)
          writing.goOnBy(chosenAt(writing.slider(GO_ON_KNOB).choices, value));
        if (knob === GRID_KNOB) setGrid(chosenAt(gridSlider.choices, value));
      },
    },
    lines: picking,
  };
  const dials = $derived.by((): readonly Slider[] =>
    closed ? [] : [lineSlider, ...knobs[panel].dials()],
  );
  /** After a copy, the button to paste is in reach. */
  const thenPaste = async (kept: Promise<boolean | undefined>) => {
    if (await kept) isMore = true;
  };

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
      picking.close();
      wanted = next;
    },
    writing,
    picking,
    hearing,
    get panel() {
      return panel;
    },
    /** Shows everything else that can be done, or goes back to the note of the line. */
    togglePanel: () => {
      isMore = panel === 'note';
      picking.close();
    },
    copy: () => thenPaste(picking.copy()),
    cut: () => thenPaste(picking.cut()),
    /** When another page opens. Nothing goes on there that can't be seen. */
    leave: () => {
      writing.stop();
      picking.close();
      hearing.hearAll();
    },
    playFrom: async () => {
      if (await hearing.playFrom()) isHeld = false;
    },
    get gridText() {
      return gridText(grid);
    },
    gridBy: (by: number) => {
      setGrid(grid + by);
    },
    /** Why there is nothing to change here, if there is not. */
    get closed() {
      return closed;
    },
    /** One line about what is shown. */
    get about() {
      return writing.isOn ? 'What you play is written down' : about;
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
    /** Which step of its bar somebody is at. */
    get stepInBar() {
      return stepInBarOf(row);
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
    /** Whether this line plays now. */
    isNow: (one: Row) => isPlaying(one, stepInRound(tape.step, shown.kind === 'beat' ? 1 : bars)),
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
      return lastStep >= inBar;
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
        ? (straight(played.at, bars, ticks) / ticks) % inBar
        : undefined;
    },
    straighten,
    nudge: (what: Turned, clicks: number) =>
      turn(what, (played) => turnedBy(played, what, clicks, steps)),
    get dials() {
      return dials;
    },
    turnBy: (knob: number, clicks: number) => {
      if (knob === LINE_KNOB) goTo(at + clicks);
      else knobs[panel].turnBy(knob, clicks);
    },
    turnTo: (knob: number, value: number) => {
      if (knob === LINE_KNOB) goTo(chosenAt(lineSlider.choices, value));
      else knobs[panel].turnTo(knob, value);
    },
  };
};

export type Listing = ReturnType<typeof createListing>;
