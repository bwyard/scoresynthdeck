import { tick } from 'svelte';
import type { Slider } from './dials';
import type { Line } from './grid';
import { createGridNotes } from './grid-notes';
import { createGridRows } from './grid-rows.svelte';
import { createGridSound } from './grid-sound.svelte';
import { beatOf } from './hits';
import { createLayerTurns } from './layer-turns';
import type { Layering } from './layering.svelte';
import type { Shown } from './listing';
import type { Listing } from './listing.svelte';
import { PIANO } from './parts';
import { SAMPLE_PAGES } from './samples';
import type { Side } from './session.svelte';
import type { Tape } from './tape.svelte';
import type { DeckEvent } from './types/DeckEvent';
import type { Part } from './types/Part';

type Around = {
  readonly tape: Tape;
  readonly layering: Layering;
  readonly listing: Pick<Listing, 'show'>;
  readonly side: () => Side;
  readonly parts: () => readonly Part[];
  readonly selected: () => number;
  readonly select: (part: number) => void;
  readonly name: (part: number) => string;
  readonly toggleHit: (at: number, part: number) => Promise<boolean>;
  readonly slidersOf: (part: Part | undefined) => readonly Slider[];
  readonly play: (event: DeckEvent) => void;
  readonly go: (side: Side) => unknown;
  readonly say: (message: string) => void;
};

const PICKING: readonly Side[] = ['sounds', 'shows', ...SAMPLE_PAGES];

export const createGrid = (around: Around) => {
  const { tape, side, parts, selected, select, go, say } = around;
  const turns = createLayerTurns(() => tape.song);
  const rows = createGridRows(around);
  const sound = createGridSound({ ...around, rows, turns });
  const notes = createGridNotes({ ...around, rows, turns });
  let isAdding = $state(false);
  let isFrom = $state(false);

  const showNew = async (of: Shown) => {
    go('grid');
    rows.choose(of);
    await tick();
    say(`${rows.line?.name ?? ''} has a row now. Touch a step`);
  };
  const addLayer = () =>
    turns.inTurn(async () => {
      const voice = parts()[PIANO];
      const isDone = voice && !tape.isBusy() && (await tape.edit({ kind: 'newSound', voice }));
      if (isDone) await showNew({ kind: 'layer', layer: tape.song.layers.length - 1 });
      else isAdding = true;
    });
  const addPad = (part: number) => {
    rows.keep(part);
    return showNew({ kind: 'beat', part });
  };

  /** The chosen sound, or the first that plays when that one is not in the beat. */
  const beatenPart = () => {
    const isIn = (part: number) => beatOf(tape.song, part).length > 0;
    const first = parts().findIndex((_, part) => isIn(part));
    return isIn(selected()) || first < 0 ? selected() : first;
  };

  return {
    get lines() {
      return rows.lines;
    },
    get at() {
      return rows.at;
    },
    get bar() {
      return rows.bar;
    },
    get bars() {
      return tape.song.bars;
    },
    isNow: rows.isNow,
    get hasSound() {
      return sound.hasSound;
    },
    choose: rows.choose,
    chooseNext: (by: number) => {
      const next = rows.lines[rows.at + by];
      if (next) rows.choose(next.of);
    },
    hold: rows.hold,
    goToBar: rows.goToBar,
    toggle: (of: Shown, at: number) => {
      rows.hold();
      rows.choose(of);
      return notes.toggle(of, at);
    },
    openRow: () => {
      const of: Shown = rows.line?.of ?? { kind: 'beat', part: selected() };
      const isMove = of.kind === 'layer' && Boolean(tape.song.layers[of.layer]?.sweep);
      rows.choose(of);
      if (of.kind === 'layer') around.listing.show(of);
      if (isMove) go('layers');
      else go(of.kind === 'beat' ? 'beat' : 'steps');
      isFrom = true;
    },
    /** From the page Layers. A slow move has no notes, and leaves Notes where it was. */
    openNotes: () => {
      const { row, isPicked } = around.layering;
      if (row && !row.isMove && (row.layer !== null || isPicked)) {
        const of: Shown =
          row.layer === null
            ? { kind: 'beat', part: beatenPart() }
            : { kind: 'layer', layer: row.layer };
        rows.choose(of);
        around.listing.show(of);
      }
      go('steps');
    },
    get isFrom() {
      return isFrom;
    },
    openSound: () => {
      if (rows.line) rows.choose(rows.line.of);
      sound.pickFor(rows.layer);
      go('sounds');
    },
    get picksFor() {
      return selected() === PIANO ? sound.pickingFor : undefined;
    },
    picked: sound.picked,
    goBack: sound.goBack,
    startAdding: () => {
      select(PIANO);
      go('sounds');
      isAdding = true;
    },
    get isAdding() {
      return isAdding;
    },
    add: async () => {
      // A second tap can come before the page is gone.
      if (!isAdding) return;
      isAdding = false;
      await (selected() === PIANO ? addLayer() : addPad(selected()));
    },
    togglePlay: async () => {
      if (!tape.playing) {
        if (tape.isBusy()) return;
        await tape.play('part');
      }
      await tape.togglePlay();
    },
    went: (to: Side) => {
      isFrom = false;
      if (!PICKING.includes(to)) {
        isAdding = false;
        sound.pickFor(undefined);
      }
      if (to !== 'grid') return;
      const isIts = ({ of }: Line) => of.kind === 'beat' && of.part === selected();
      const isLayer = rows.layer !== undefined && selected() === PIANO;
      const next = isLayer ? rows.line : (rows.lines.find(isIts) ?? rows.line);
      if (next) rows.choose(next.of);
    },
    forget: () => {
      rows.forget();
      notes.forget();
      sound.pickFor(undefined);
    },
    /** The keys sound like the piano, but what they play is for the chosen row. */
    heard: (part: number, note: number) => {
      const own = part === PIANO && side() === 'grid' ? sound.voice : undefined;
      notes.heard(own ?? parts()[part], note);
    },
    hit: (part: number) => {
      const isIts = ({ of }: Line) =>
        of.kind === 'beat'
          ? of.part === part
          : rows.voiceOf(of.layer) !== undefined &&
            tape.song.layers[of.layer]?.notes.some((note) => note.part === part);
      const its = rows.lines.find(isIts);
      if (its) rows.choose(its.of);
      else if (!rows.line) select(part);
    },
    get part() {
      return rows.part;
    },
    /** The layer that the knobs turn. One that has no sound yet has the piano's. */
    get turnedLayer() {
      return sound.turnedLayer;
    },
    get dials() {
      return sound.dials;
    },
    turnBy: sound.turnBy,
    turnTo: sound.turnTo,
    follow: () => {
      if (side() === 'grid') rows.follow();
    },
  };
};

export type Grid = ReturnType<typeof createGrid>;
