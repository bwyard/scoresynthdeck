import { tick, untrack } from 'svelte';
import type { Slider } from './dials';
import {
  aboutLayer,
  beatCells,
  isEmptyLayer,
  layerCells,
  type Line,
  noteBefore,
  notesOn,
  withOwnNames,
} from './grid';
import { beatOf } from './hits';
import { layerName } from './layers';
import { type Layering, LOUD_KNOB, loudnessSlider } from './layering.svelte';
import type { Listing } from './listing.svelte';
import { closedText, isSameShown, isWaiting, type Shown } from './listing';
import { type Before, isSameVoice, soundKey } from './mine';
import { inRange, MIDDLE_C, noteName } from './notes';
import { PIANO, setKnob, TURN, VOLUME_KNOB } from './parts';
import type { Side } from './session.svelte';
import { SAMPLE_PAGES } from './samples';
import { STEP_TICKS, stepInRound, STEPS } from './song';
import { isPartOff } from './strip';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { DeckEvent } from './types/DeckEvent';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
import type { Part } from './types/Part';

/** The sound of the piano, and where it came from. */
export type Held = Before & { readonly before?: Before | undefined };

/** What the page has to know about the rest. */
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
  /** What the knobs of the chosen part do. */
  readonly own: () => readonly Slider[];
  readonly play: (event: DeckEvent) => void;
  readonly piano: {
    readonly now: () => Held | undefined;
    /** Shows another sound for it. */
    readonly set: (held: Held) => void;
    /** Gives it another sound. */
    readonly wear: (held: Held) => void;
  };
  readonly go: (side: Side) => unknown;
  readonly say: (message: string) => void;
};

/** The pages where somebody picks a sound for a row, or for a new one. */
const PICKING: readonly Side[] = ['sounds', 'shows', ...SAMPLE_PAGES];
/** The deck tells of a sound that it was given within this time. */
const TOLD = 300;
const TAKEN = 'Taken out. Undo brings it back';
const ADDED = 'Added. Undo takes it away';

/** Everything in the open part, each sound as a row of steps. */
export const createGrid = (around: Around) => {
  const { tape, layering, name, piano, side, say } = around;
  let wanted = $state.raw<Shown | undefined>();
  /** Sounds without any step that keep their row, and the part where that is. */
  let stays = $state.raw<{ readonly section: number; readonly parts: readonly number[] }>({
    section: 0,
    parts: [],
  });
  /** What the next note of an empty layer sounds like. */
  let waiting = $state.raw<
    Readonly<Record<string, { readonly held: Held; readonly name: string }>>
  >({});
  /** The last note that somebody played with each sound. */
  let played: Readonly<Record<string, number>> = {};
  /** What the piano had before it got the sound of a row. */
  let lent: Held | undefined;
  let begun: Held | undefined;
  let changedAt = 0;
  /** How many changes of a sound are on their way. */
  let sending = $state(0);
  let wantedBar = $state(0);
  /** Whether the page stays at a bar while the song plays. It follows again after the next Play. */
  let isHeld = $derived<boolean>(tape.playing && false);
  let isAdding = $state(false);
  let isFrom = $state(false);
  const inTurn = createTurns();

  const song = $derived(tape.song);
  const step = $derived(stepInRound(tape.step, song.bars));
  const isFollowing = $derived(!isHeld && step !== null);
  const bar = $derived(
    isFollowing ? Math.floor((step ?? 0) / STEPS) : inRange(wantedBar, 0, song.bars - 1),
  );
  const hold = () => {
    wantedBar = bar;
    isHeld = true;
  };

  const keyOf = (layer: number) => `${String(song.open)} ${String(layer)}`;
  const isKept = (part: number) => stays.section === song.open && stays.parts.includes(part);
  const beatLine = (part: number): Line => ({
    of: { kind: 'beat', part },
    name: name(part),
    about: song.beat.muted || isPartOff(song.mixer, part) ? 'off' : '',
    cells: beatCells(beatOf(song, part), around.parts()[part]?.note),
  });
  const layerLine = (layer: Layer, index: number): Line => {
    const level = layering.rows[index + 1];
    const empty = isEmptyLayer(layer) ? waiting[keyOf(index)] : undefined;
    return {
      of: { kind: 'layer', layer: index },
      name: empty?.name ?? layerName(layer),
      about: level ? aboutLayer(level, layer, song) : '',
      closed: closedText(layer),
      cells: layerCells(layer, song, bar),
    };
  };
  const lines = $derived(
    withOwnNames([
      ...around.parts().flatMap((_, part) => {
        const isHere = isKept(part) || beatOf(song, part).length > 0;
        return isHere ? [beatLine(part)] : [];
      }),
      ...song.layers.map(layerLine),
    ]),
  );
  const at = $derived(
    Math.max(
      lines.findIndex(({ of }) => wanted !== undefined && isSameShown(of, wanted)),
      0,
    ),
  );
  const line = $derived(lines[at]);

  /** The one sound of a layer, or what its first note gets. */
  const heldBy = (index: number): Held | undefined => {
    const layer = song.layers[index];
    if (layer?.voice) return { part: layer.voice, place: undefined };
    if (!layer || !isEmptyLayer(layer)) return undefined;
    return waiting[keyOf(index)]?.held ?? lent ?? piano.now();
  };
  const partOf = (of: Shown | undefined) => (of?.kind === 'beat' ? of.part : PIANO);
  const giveBack = () => {
    const id = lent?.part.sample?.id;
    const isThere = id === undefined || song.samples.some((sample) => sample.id === id);
    if (lent && isThere) piano.wear(lent);
    lent = undefined;
  };
  /** The keys play the chosen row. For a layer that is the piano, which has its own sound back later. */
  const lend = (of: Shown | undefined) => {
    if (of?.kind !== 'layer') return;
    const held = heldBy(of.layer);
    if (!held) {
      giveBack();
      return;
    }
    const now = piano.now();
    lent ??= now;
    if (!now || isSameVoice(now.part, held.part)) return;
    changedAt = performance.now();
    piano.wear(held);
  };
  const choose = (of: Shown) => {
    wanted = of;
    layering.choose(of.kind === 'layer' ? of.layer + 1 : 0);
    around.select(partOf(of));
    lend(of);
  };
  /** Gives all notes of a layer the sound of the piano. */
  const dress = async (layer: number, knob: number | null) => {
    const held = piano.now();
    if (!held) return;
    if (!song.layers[layer]?.voice) {
      const key = keyOf(layer);
      if (waiting[key]) waiting = { ...waiting, [key]: { held, name: name(PIANO) } };
      return;
    }
    sending += 1;
    await tape.edit({ kind: 'voice', layer, voice: held.part, knob });
    sending -= 1;
  };
  const keep = (part: number) => {
    if (isKept(part)) return;
    const parts = stays.section === song.open ? stays.parts : [];
    stays = { section: song.open, parts: [...parts, part] };
  };

  const heard = (part: Part | undefined, note: number) => {
    if (part) played = { ...played, [soundKey(part)]: note };
  };
  const lastWith = (part: Part | undefined) => part && played[soundKey(part)];
  /** What a touch on an empty step of a layer does. */
  const nextIn = (layer: number, at: number) => {
    const own = song.layers[layer];
    const before = own && noteBefore(own.notes, at);
    const place = { layer, at, length: STEP_TICKS };
    const last = lastWith(heldBy(layer)?.part);
    return before
      ? ({ kind: 'like', ...place, index: before.index, note: last ?? before.note.note } as const)
      : ({ kind: 'add', ...place, part: PIANO, note: last ?? MIDDLE_C } as const);
  };
  const putIn = async (layer: number, at: number) => {
    const held = heldBy(layer);
    const how = nextIn(layer, at);
    if (!(await tape.edit({ kind: 'note', how }))) return;
    say(`Added ${noteName(how.note)}. Undo takes it away`);
    // The deck can hear of the new sound of the piano a moment after the note.
    const voice = song.layers[layer]?.voice;
    if (how.kind === 'add' && held && voice && !isSameVoice(voice, held.part))
      await tape.edit({ kind: 'voice', layer, voice: held.part, knob: null });
  };
  const takeOut = async (layer: number, at: number, here: readonly Note[]) => {
    const old = song.layers[layer];
    const held = heldBy(layer);
    const span = { track: { kind: 'layer', layer }, from: at, to: at + STEP_TICKS } as const;
    if (!(await tape.edit({ kind: 'notes', how: { kind: 'takeAway', span } }))) return;
    if (old && held && song.layers[layer]?.notes.length === 0) {
      heard(held.part, lastWith(held.part) ?? here[0]?.note ?? MIDDLE_C);
      waiting = { ...waiting, [keyOf(layer)]: { held, name: layerName(old) } };
    }
    say(
      here.length === 1 ? TAKEN : `${String(here.length)} notes taken out. Undo brings them back`,
    );
  };
  /** One after the other, so that a quick second touch takes out what the first one put in. */
  const toggleNote = (layer: number, at: number) => {
    const [open, count] = [song.open, song.layers.length];
    return inTurn(async () => {
      // With a layer less, or in another part, that number can be another layer.
      const isOther = song.open !== open || song.layers.length < count;
      if (isOther || tape.isBusy()) return;
      const here = notesOn(song.layers[layer]?.notes ?? [], at);
      await (here.length > 0 ? takeOut(layer, at, here) : putIn(layer, at));
    });
  };
  const toggleHit = async (part: number, at: number) => {
    const isFilled = beatOf(song, part).some((one) => one.at === at);
    keep(part);
    if (await around.toggleHit(at, part)) say(isFilled ? TAKEN : ADDED);
  };

  const level = $derived(line?.of.kind === 'layer' ? layering.rows[line.of.layer + 1] : undefined);
  const hasSound = $derived(line?.of.kind !== 'layer' || heldBy(line.of.layer) !== undefined);
  /** The knobs of the sound of the chosen row. How loud a layer is belongs to the layer. */
  const dials = $derived.by((): readonly Slider[] => {
    if (!level) return around.own();
    const own = hasSound ? around.own().filter(({ knob }) => knob !== VOLUME_KNOB) : [];
    return level.isMove ? own : [...own, { ...loudnessSlider(level), knob: VOLUME_KNOB }];
  });
  /** A pad and an empty part turn as everywhere else. A layer takes what the piano gets. */
  const turn = (knob: number, next: (now: number) => number) => {
    const part = partOf(line?.of);
    const settings = around.parts()[part];
    if (!settings || !hasSound) return;
    const now = knob === VOLUME_KNOB ? settings.volume : (settings.knobs[knob] ?? 0);
    const value = inRange(next(now));
    around.play(setKnob(part, knob, value));
    const held = piano.now();
    if (line?.of.kind !== 'layer' || !held) return;
    changedAt = performance.now();
    piano.set({ ...held, part: { ...held.part, knobs: held.part.knobs.with(knob, value) } });
    void dress(line.of.layer, knob);
  };
  const isLoudness = (knob: number) => level !== undefined && knob === VOLUME_KNOB;
  const chooseLevel = () => {
    if (level) layering.choose((level.layer ?? -1) + 1);
  };

  const showNew = async (of: Shown) => {
    around.go('grid');
    choose(of);
    await tick();
    say(`${line?.name ?? ''} has a row now. Touch a step`);
  };
  const addLayer = () =>
    inTurn(async () => {
      const held = piano.now();
      if (!held || tape.isBusy() || !(await tape.edit({ kind: 'newLayer' }))) return;
      const layer = song.layers.findIndex(isWaiting);
      waiting = { ...waiting, [keyOf(layer)]: { held, name: name(PIANO) } };
      lent = begun;
      await showNew({ kind: 'layer', layer });
    });
  const addPad = (part: number) => {
    keep(part);
    return showNew({ kind: 'beat', part });
  };
  const follow = (now: Held | undefined) => {
    if (line?.of.kind !== 'layer') return;
    const { layer } = line.of;
    const held = heldBy(layer);
    if (now && held && !isSameVoice(now.part, held.part)) void dress(layer, null);
  };
  /** Another part, Undo or a change on another page can give the chosen row another sound. */
  const lendAgain = () => {
    if (side() !== 'grid' || sending > 0 || line?.of.kind !== 'layer') return;
    const { of } = line;
    if (song.layers[of.layer])
      untrack(() => {
        lend(of);
      });
  };
  /** On the page of sounds the row takes what is picked. */
  const dressAgain = () => {
    const now = piano.now();
    untrack(() => {
      const isFor = PICKING.includes(side()) && !isAdding && lent !== undefined;
      if (isFor) follow(now);
    });
  };

  return {
    get lines() {
      return lines;
    },
    get at() {
      return at;
    },
    get bar() {
      return bar;
    },
    get bars() {
      return song.bars;
    },
    isNow: (one: number) => step === bar * STEPS + one,
    /** Whether the chosen row has one sound, which can be another one. */
    get hasSound() {
      return hasSound;
    },
    choose,
    chooseNext: (by: number) => {
      const next = lines[at + by];
      if (next) choose(next.of);
    },
    hold,
    goToBar: (next: number) => {
      isHeld = true;
      wantedBar = inRange(next, 0, song.bars - 1);
    },
    toggle: (of: Shown, at: number) => {
      hold();
      choose(of);
      return of.kind === 'beat' ? toggleHit(of.part, at) : toggleNote(of.layer, at);
    },
    /** Goes to everything that there is for the chosen row alone. */
    openRow: () => {
      const of: Shown = line?.of ?? { kind: 'beat', part: around.selected() };
      const isMove = of.kind === 'layer' && Boolean(song.layers[of.layer]?.sweep);
      if (of.kind === 'layer') around.listing.show(of);
      if (isMove) around.go('layers');
      else around.go(of.kind === 'beat' ? 'beat' : 'steps');
      isFrom = true;
    },
    /** Whether the page that is open was opened from here. */
    get isFrom() {
      return isFrom;
    },
    /** Goes to the sounds, where the chosen row can get another one. */
    openSound: () => {
      if (line) choose(line.of);
      around.go('sounds');
    },
    /** Looks for a sound to add. The piano has it then, so that every pad stays as it is. */
    startAdding: () => {
      giveBack();
      begun = piano.now();
      around.select(PIANO);
      around.go('sounds');
      isAdding = true;
    },
    get isAdding() {
      return isAdding;
    },
    add: () => {
      const part = around.selected();
      return part === PIANO ? addLayer() : addPad(part);
    },
    togglePlay: async () => {
      if (!tape.playing) {
        if (tape.isBusy()) return;
        await tape.play('part');
      }
      await tape.togglePlay();
    },
    /** Another page opens. */
    went: (next: Side) => {
      isFrom = false;
      if (next === 'grid') {
        const its = lines.find(({ of }) => of.kind === 'beat' && of.part === around.selected());
        const first = its ?? line;
        if (first) choose(first.of);
        return;
      }
      if (PICKING.includes(next)) return;
      isAdding = false;
      giveBack();
    },
    /** Another song has other sounds. */
    forget: () => {
      lent = undefined;
      waiting = {};
      played = {};
    },
    /** Somebody played this, and did not only try a sound. */
    heard: (part: number, note: number) => {
      heard(around.parts()[part], note);
    },
    /** The knob of a MIDI device turns the piano in the deck itself. The chosen row takes that too. */
    told: () => {
      const isNews = sending === 0 && performance.now() - changedAt > TOLD;
      if (side() === 'grid' && isNews) follow(piano.now());
    },
    /** A pad was hit. Its row is the chosen one then, if it has one. */
    hit: (part: number) => {
      const isIts = ({ of }: Line) =>
        of.kind === 'beat'
          ? of.part === part
          : heldBy(of.layer) !== undefined &&
            song.layers[of.layer]?.notes.some((note) => note.part === part);
      const its = lines.find(isIts);
      if (its) choose(its.of);
      else around.select(line ? partOf(line.of) : part);
    },
    get keysPart() {
      return line ? partOf(line.of) : around.selected();
    },
    get dials() {
      return dials;
    },
    turnBy: (knob: number, clicks: number) => {
      chooseLevel();
      if (isLoudness(knob)) layering.turnBy(LOUD_KNOB, clicks);
      else turn(knob, (now) => now + clicks * TURN);
    },
    turnTo: (knob: number, value: number) => {
      chooseLevel();
      if (isLoudness(knob)) layering.turnTo(LOUD_KNOB, value);
      else turn(knob, () => value);
    },
    lendAgain,
    dressAgain,
  };
};

export type Grid = ReturnType<typeof createGrid>;
