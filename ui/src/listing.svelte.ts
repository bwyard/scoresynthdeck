import { beatOf } from './hits';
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
import { spotText, USUAL } from './listing-text';
import { noteSliders, type Turned, turnedBy, turnedTo, TURNS } from './note-knobs';
import { isWaiting } from './layers';
import { changeOf, createNoteChanges } from './note-changes.svelte';
import { inRange, noteName } from './notes';
import type { Shows } from './off-screen';
import { createPicking } from './picking.svelte';
import { createShown } from './shown.svelte';
import { stepInRound, TICKS_IN_BAR } from './song';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { NoteChange } from './types/NoteChange';
import { createWriting } from './writing.svelte';

type Around = {
  readonly tape: Tape;
  readonly selected: () => number;
  readonly parts: () => number;
  readonly name: (part: number) => string;
  readonly soundOf: (part: number) => string | undefined;
  readonly noteFor: (part: number) => number;
  readonly hear: (how: NoteChange) => void;
  readonly place: () => number;
  readonly shows: Shows;
  readonly say: (message: string) => void;
};

const WRITES = 'What you play is written down';
const LINE_KNOB = 0;
const FIRST_TURN = 1;
const GO_ON_KNOB = 1;
const GRID_KNOB = 2;
/** 'more' has the buttons that are not for one note. */
type Panel = 'note' | 'extra' | 'more' | 'lines';

export const createListing = (around: Around) => {
  const { tape, parts, name, noteFor, hear, shows, say } = around;
  let open = $state<Exclude<Panel, 'lines'>>('note');
  const grids = $state({ layer: FIRST_GRID, beat: FIRST_GRID });
  const shown = createShown(around);
  let spot = $state.raw<Spot>({ step: 0, nth: 0 });
  const holding = createHold(tape);

  const grid = $derived(grids[shown.now.kind]);
  const ticks = $derived(ticksOf(grid));
  const inBar = $derived(TICKS_IN_BAR / ticks);
  const bars = $derived(shown.bars);
  const rows = $derived.by(() => {
    if (shown.layer) return layerRows(shown.layer, bars, ticks);
    return shown.now.kind === 'beat' ? beatRows(beatOf(tape.song, shown.now.part), ticks) : [];
  });
  const lastStep = $derived(lastStepOf(rows));
  const at = $derived(rowAt(rows, spot));
  const row = $derived<Row>(rows[at] ?? { step: 0, ticks, nth: 0 });

  const show = (next: Shown) => {
    picking.close();
    shown.show(next);
  };

  const isRecording = () => tape.recording || tape.listening;
  const cursor: Cursor = {
    tape,
    say,
    shown: () => shown.now,
    show: shown.show,
    isClosed: () => shown.closed !== undefined,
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
    count: () => lastStep + 1,
    adding: () => ({ part: shown.partOfNewNotes, note: noteFor(shown.partOfNewNotes) }),
    isBusy: tape.isBusy,
    inTurn: createTurns(),
  };
  const writing = createWriting(cursor);
  const picking = createPicking(cursor, shows('Fill with'));
  const hearing = createHearing(cursor, around.place);
  const notes = createNoteChanges({
    cursor,
    bars: () => bars,
    spot: () => spot,
    goTo: (next) => {
      spot = next;
    },
    hold: holding.hold,
  });
  const extras = createExtras({
    shown: () => shown.now,
    row: () => row,
    parts,
    name,
    soundOf: around.soundOf,
    soundAt: (index) => shown.layer?.notes[index]?.sound,
    onLine: notes.onLine,
    change: notes.change,
  });

  const closeExtras = () => {
    if (open === 'extra') open = 'note';
  };
  const newLayer = async () => {
    if (tape.isBusy()) return;
    closeExtras();
    await tape.edit({ kind: 'newLayer' });
    shown.show({ kind: 'layer', layer: tape.song.layers.findIndex(isWaiting) });
    spot = { step: 0, nth: 0 };
    say('Play a key, then press Add');
  };
  const goTo = (next: number) => {
    const to = rows[inRange(next, 0, rows.length - 1)];
    if (!to) return;
    holding.hold();
    if (to === row) return;
    spot = { step: to.step, nth: to.nth };
    // Not in between what plays, and never into a recording.
    if (to.played && !tape.playing && !isRecording())
      hear(changeOf(shown.now, to, 'note', to.played.note));
  };
  const steps = $derived(bars * inBar);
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
  /** No note is changed by it. */
  const setGrid = (next: number) => {
    const { step, played } = row;
    const moment = played?.at ?? step * ticks;
    grids[shown.now.kind] = inRange(next, 0, GRIDS.length - 1);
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
    if (what) void notes.turn(what, (played) => next(played, what));
  };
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
    shown.closed ? [] : [lineSlider, ...knobs[panel].dials()],
  );
  const thenPaste = async (kept: Promise<boolean | undefined>) => {
    if (await kept) open = 'more';
  };

  return {
    get list() {
      return {
        name: 'What to show',
        names: shown.choices.map(({ name }) => name),
        at: shown.at,
        pick: (at: number) => {
          const choice = shown.choices[at];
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
    showExtras: () => {
      open = 'extra';
    },
    copy: () => thenPaste(picking.copy()),
    cut: () => thenPaste(picking.cut()),
    /** Nothing goes on there that can't be seen. */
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
    get closed() {
      return shown.closed;
    },
    get about() {
      return writing.isOn ? WRITES : shown.about;
    },
    get news() {
      if (shown.closed) return undefined;
      if (writing.isOn) return WRITES;
      return shown.layer && shown.about !== USUAL ? shown.about : undefined;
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
    get stepInBar() {
      return stepInBarOf(row);
    },
    get adds() {
      return noteName(noteFor(shown.partOfNewNotes));
    },
    get hasChords() {
      return shown.now.kind === 'layer';
    },
    get hasLoudness() {
      return shown.now.kind === 'layer';
    },
    isNow: (one: Row) => isPlaying(one, stepInRound(tape.step, bars)),
    get isFollowing() {
      return tape.playing && !holding.isHeld;
    },
    hold: holding.hold,
    goTo,
    goToBar,
    get hasBars() {
      return lastStep >= inBar;
    },
    newLayer: () => cursor.inTurn(newLayer),
    add: notes.add,
    toggle: notes.toggle,
    move: notes.move,
    get rightStep() {
      const { played } = row;
      return shows('Put on step') && played?.late && played.at !== undefined
        ? (straight(played.at, bars, ticks) / ticks) % inBar
        : undefined;
    },
    straighten: notes.straighten,
    nudge: (what: Turned, clicks: number) =>
      notes.turn(what, (played) => turnedBy(played, what, clicks, steps)),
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
