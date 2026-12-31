import { beatOf, hitAt, moveHit } from './hits';
import type { Cursor } from './cursor';
import { chosenAt, listSlider, type Slider } from './dials';
import { createExtras } from './extras.svelte';
import { createHearing } from './hearing.svelte';
import { createHold } from './hold.svelte';
import {
  beatRows,
  FIRST_GRID,
  GRIDS,
  gridText,
  isPlaying,
  isSameShown,
  lastStepOf,
  layerRows,
  type Listed,
  type Row,
  rowAt,
  type Shown,
  type Spot,
  stepInBarOf,
  straight,
  ticksOf,
} from './listing';
import { closedText, hiddenText, spotText, USUAL } from './listing-text';
import { noteSliders, type Turned, turnedBy, turnedTo, TURNS } from './note-knobs';
import { isWaiting, layerName } from './layers';
import { inRange, noteName } from './notes';
import type { Shows } from './off-screen';
import { partName, PIANO } from './parts';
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
  /** Its sound, which another pad can have too. */
  readonly soundOf: (part: number) => string | undefined;
  /** The note that a part adds. */
  readonly noteFor: (part: number) => number;
  readonly hear: (how: NoteChange) => void;
  /** The place in the order of the song that somebody works at. */
  readonly place: () => number;
  readonly shows: Shows;
  readonly say: (message: string) => void;
};

const WRITES = 'What you play is written down';
const LINE_KNOB = 0;
const FIRST_TURN = 1;
const GO_ON_KNOB = 1;
const GRID_KNOB = 2;
/** What the buttons are for: one note, what it has more, everything else, or the lines that are picked. */
type Panel = 'note' | 'extra' | 'more' | 'lines';

/** The list of steps: which layer it shows, where somebody is in it, and every change of a note. */
export const createListing = (around: Around) => {
  const { tape, selected, parts, name, noteFor, hear, shows, say } = around;
  let open = $state<Exclude<Panel, 'lines'>>('note');
  /** How finely the layers are shown, and the beats. */
  const grids = $state({ layer: FIRST_GRID, beat: FIRST_GRID });
  let wanted = $state.raw<Shown | undefined>();
  let spot = $state.raw<Spot>({ step: 0, nth: 0 });
  const holding = createHold(tape);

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
    const isNew = layer.notes.length === 0 && layer.voice !== undefined;
    if (isNew && selected() === PIANO) return `A note here gets ${layerName(layer)}`;
    return isNew || isWaiting(layer)
      ? `A note here gets ${name(selected())}`
      : hiddenText(layer, bars);
  });

  const grid = $derived(grids[shown.kind]);
  const ticks = $derived(ticksOf(grid));
  const inBar = $derived(TICKS_IN_BAR / ticks);
  /** A layer can be shorter than its part. The beat goes round every bar. */
  const bars = $derived(shown.kind === 'beat' ? 1 : roundOf(layer, tape.song));
  const beat = $derived(shown.kind === 'beat' ? beatOf(tape.song, shown.part) : []);
  const rows = $derived.by(() => (layer ? layerRows(layer, bars, ticks) : beatRows(beat, ticks)));
  const at = $derived(rowAt(rows, spot));
  const row = $derived<Row>(rows[at] ?? { step: 0, ticks, nth: 0 });

  const choices = $derived.by((): readonly { shown: Shown; name: string }[] => {
    const beats = Array.from({ length: parts() }, (_, part) => part).filter(
      (part) =>
        part === selected() ||
        (shown.kind === 'beat' && part === shown.part) ||
        beatOf(tape.song, part).length > 0,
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

  const chosen = $derived(choices.findIndex((choice) => isSameShown(choice.shown, shown)));
  /** Opens a layer, or the beat of a sound. */
  const show = (next: Shown) => {
    picking.close();
    wanted = next;
  };

  const isRecording = () => tape.recording || tape.listening;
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
      holding.hold();
      const from = whereNow(before);
      const mine = rows[rowAt(rows, from)];
      if (closed || !mine || !isSameShown(of, shown)) return undefined;
      return tape.isBusy() ? undefined : act(mine, from);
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
      holding.hold();
      spot = { step, nth: 0 };
    },
    mark: () => {
      const before = spot;
      return () => spot === before;
    },
    ticks: () => ticks,
    count: () => lastStepOf(rows) + 1,
    adding: () => ({ part: adding, note: noteFor(adding) }),
    isBusy: tape.isBusy,
    inTurn,
  };
  const writing = createWriting(cursor);
  const picking = createPicking(cursor, shows('Fill with'));
  const hearing = createHearing(cursor, around.place);
  const change = (how: NoteChange) => tape.edit({ kind: 'note', how });

  const extras = createExtras({
    shown: () => shown,
    row: () => row,
    parts,
    name,
    soundOf: around.soundOf,
    soundAt: (index) => layer?.notes[index]?.sound,
    onLine,
    change,
  });

  const add = async ({ step }: Row) => {
    const note = noteFor(adding);
    if (rows.some((one) => one.step === step && one.played?.note === note)) {
      say(`${noteName(note)} is here. Play another key`);
      return;
    }
    const before = spot;
    await change(
      shown.kind === 'beat'
        ? hitAt(shown.part, step * ticks, note)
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
  /** So that a note can be added where there is none. */
  const closeExtras = () => {
    if (open === 'extra') open = 'note';
  };
  const newLayer = async () => {
    if (tape.isBusy()) return;
    closeExtras();
    await tape.edit({ kind: 'newLayer' });
    wanted = { kind: 'layer', layer: tape.song.layers.findIndex(isWaiting) };
    spot = { step: 0, nth: 0 };
    say('Play a key, then press Add');
  };
  const takeAway = async ({ step }: Row, { index = 0, at = step * ticks }: Listed) => {
    const isDone = await (shown.kind === 'beat'
      ? tape.edit(hitAt(shown.part, at, null))
      : change({ kind: 'remove', layer: shown.layer, index }));
    if (isDone) say('Taken out. Undo brings it back');
  };
  const changeOf = (what: Turned, { step, played }: Row, value: number): NoteChange => {
    if (shown.kind === 'beat') return hitAt(shown.part, played?.at ?? step * ticks, value);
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
  const moveInBeat = (part: number, from: Spot, [at, to]: readonly [number, number]) => {
    if (beat.some((one) => one.at === to)) {
      say(`Step ${String(Math.floor(to / ticks) + 1)} has a note already`);
      return undefined;
    }
    return follow(from, moveHit(part, at, to), ({ played }) => played?.at === to);
  };
  const moveTo = (from: Spot, to: number, { index = 0, at = 0 }: Listed) => {
    if (shown.kind === 'beat') return moveInBeat(shown.part, from, [at, to]);
    const how = { kind: 'move', layer: shown.layer, index, at: to } as const;
    return follow(from, how, (one) => one.played?.index === index);
  };
  const move = (by: number) =>
    onLine(({ step, played }, from) => {
      const to = step + by;
      if (!played || to < 0 || to > lastStep) return undefined;
      return moveTo(from, (played.at ?? 0) + by * ticks, played);
    });
  const straighten = () =>
    onLine(({ played }, from) => {
      if (!played?.late || played.at === undefined) return undefined;
      return moveTo(from, straight(played.at, bars, ticks), played);
    });

  const goTo = (next: number) => {
    const to = rows[inRange(next, 0, rows.length - 1)];
    if (!to) return;
    holding.hold();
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
    const { step, played } = row;
    const moment = played?.at ?? step * ticks;
    grids[shown.kind] = inRange(next, 0, GRIDS.length - 1);
    const isSame = (one?: Listed) => one?.at === played?.at && one?.index === played?.index;
    const same = played && rows.find((one) => isSame(one.played));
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

  const hasGoOn = shows('Go on by');
  const panel = $derived<Panel>(picking.isOpen ? 'lines' : open);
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
      dials: () => [...(hasGoOn ? [writing.slider(GO_ON_KNOB)] : []), gridSlider],
      turnBy: (knob, clicks) => {
        if (hasGoOn && knob === GO_ON_KNOB) writing.goOnFurther(clicks);
        if (knob === GRID_KNOB) setGrid(grid + clicks);
      },
      turnTo: (knob, value) => {
        if (hasGoOn && knob === GO_ON_KNOB)
          writing.goOnBy(chosenAt(writing.slider(GO_ON_KNOB).choices, value));
        if (knob === GRID_KNOB) setGrid(chosenAt(gridSlider.choices, value));
      },
    },
    extra: extras,
    lines: picking,
  };
  const dials = $derived.by((): readonly Slider[] =>
    closed ? [] : [lineSlider, ...knobs[panel].dials()],
  );
  /** After a copy, the button to paste is in reach. */
  const thenPaste = async (kept: Promise<boolean | undefined>) => {
    if (await kept) open = 'more';
  };

  return {
    /** All that it can show. */
    get list() {
      return {
        name: 'What to show',
        names: choices.map(({ name }) => name),
        at: chosen,
        pick: (at: number) => {
          const choice = choices[at];
          if (choice) show(choice.shown);
        },
      };
    },
    show,
    writing,
    picking,
    hearing,
    extras,
    get panel() {
      return panel;
    },
    get isMore() {
      return panel === 'more';
    },
    /** Shows everything else that can be done, or goes back to the note of the line. */
    togglePanel: () => {
      open = panel === 'note' ? 'more' : 'note';
      picking.close();
    },
    showMore: (isShown: boolean) => {
      if (isShown) {
        open = 'more';
        picking.close();
      } else if (open === 'more') open = 'note';
    },
    /** Shows what the note of this line can have beyond the note itself. */
    showExtras: () => {
      open = 'extra';
    },
    copy: () => thenPaste(picking.copy()),
    cut: () => thenPaste(picking.cut()),
    /** When another page opens. Nothing goes on there that can't be seen. */
    leave: () => {
      writing.stop();
      open = 'note';
      picking.close();
      hearing.hearAll();
    },
    playFrom: async () => {
      if (await hearing.playFrom()) holding.letGo();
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
      return writing.isOn ? WRITES : about;
    },
    /** The part of it that is not always so. */
    get news() {
      if (closed) return undefined;
      if (writing.isOn) return WRITES;
      return layer && about !== USUAL ? about : undefined;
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
    isNow: (one: Row) => isPlaying(one, stepInRound(tape.step, bars)),
    get isFollowing() {
      return tape.playing && !holding.isHeld;
    },
    /** Lets the list stay where a finger moves it. */
    hold: () => {
      holding.hold();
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
      return shows('Put on step') && played?.late && played.at !== undefined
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
