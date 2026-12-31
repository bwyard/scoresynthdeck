import { tick } from 'svelte';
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
import { isSameVoice, soundKey } from './mine';
import { inRange, MIDDLE_C, noteName } from './notes';
import { PIANO, setKnob, TURN, VOLUME_KNOB } from './parts';
import type { Side } from './session.svelte';
import { cutOf, SAMPLE_PAGES } from './samples';
import { STEP_TICKS, stepInRound, STEPS } from './song';
import { isPartOff } from './strip';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { DeckEvent } from './types/DeckEvent';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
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
  readonly own: () => readonly Slider[];
  readonly slidersOf: (part: Part) => readonly Slider[];
  readonly play: (event: DeckEvent) => void;
  readonly go: (side: Side) => unknown;
  readonly say: (message: string) => void;
};

const PICKING: readonly Side[] = ['sounds', 'shows', ...SAMPLE_PAGES];
const TAKEN = 'Taken out. Undo brings it back';
const ADDED = 'Added. Undo takes it away';
const NONE = { section: 0, parts: [] };

type Place = { readonly section: number; readonly count: number; readonly layer: number };

export const createGrid = (around: Around) => {
  const { tape, layering, name, side, say } = around;
  let wanted = $state.raw<Shown | undefined>();
  let stays = $state.raw<{ readonly section: number; readonly parts: readonly number[] }>(NONE);
  let emptied = $state.raw<(Place & { readonly voice: Part; readonly name: string }) | undefined>();
  let picksFor = $state.raw<Place | undefined>();
  let played: Readonly<Record<string, number>> = {};
  let wantedBar = $state(0);
  /** Written to by hand, and false again after the next Play. */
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

  const placeOf = (layer: number): Place => ({
    section: song.open,
    count: song.layers.length,
    layer,
  });
  // With a layer less, or in another part, that number can be another layer.
  const isThere = ({ section, count }: Place) =>
    song.open === section && song.layers.length >= count;
  const inLayer = (layer: number, act: () => Promise<unknown>) => {
    const place = placeOf(layer);
    return inTurn(async () => {
      if (isThere(place)) await act();
    });
  };
  /** The song lets go of a sample that nothing plays. */
  const hasSample = (part: Part) => {
    const id = cutOf(part)?.id;
    return id === undefined || song.samples.some((sample) => sample.id === id);
  };
  const emptiedAt = (index: number) => {
    const layer = song.layers[index];
    const isIts = emptied?.layer === index && isThere(emptied) && hasSample(emptied.voice);
    return isIts && layer && isEmptyLayer(layer) ? emptied : undefined;
  };
  const isKept = (part: number) => stays.section === song.open && stays.parts.includes(part);
  const beatLine = (part: number): Line => ({
    of: { kind: 'beat', part },
    name: name(part),
    about: song.beat.muted || isPartOff(song.mixer, part) ? 'off' : '',
    cells: beatCells(beatOf(song, part), around.parts()[part]?.note),
  });
  const layerLine = (layer: Layer, index: number): Line => {
    const level = layering.rows[index + 1];
    const own = isEmptyLayer(layer) ? (emptiedAt(index)?.name ?? name(PIANO)) : layerName(layer);
    return {
      of: { kind: 'layer', layer: index },
      name: own,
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

  const ownVoiceOf = (index: number) => song.layers[index]?.voice ?? emptiedAt(index)?.voice;
  /** The first note of an empty layer gets the sound of the piano. */
  const voiceOf = (index: number) => {
    const layer = song.layers[index];
    const isEmpty = layer !== undefined && isEmptyLayer(layer);
    return ownVoiceOf(index) ?? (isEmpty ? around.parts()[PIANO] : undefined);
  };
  const partOf = (of: Shown | undefined) => (of?.kind === 'beat' ? of.part : PIANO);
  const choose = (of: Shown) => {
    wanted = of;
    layering.choose(of.kind === 'layer' ? of.layer + 1 : 0);
    around.select(partOf(of));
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
  const nextIn = (layer: number, at: number) => {
    const own = song.layers[layer];
    const before = own && noteBefore(own.notes, at);
    const place = { layer, at, length: STEP_TICKS };
    const last = lastWith(voiceOf(layer));
    return before
      ? ({ kind: 'like', ...place, index: before.index, note: last ?? before.note.note } as const)
      : ({ kind: 'add', ...place, part: PIANO, note: last ?? MIDDLE_C } as const);
  };
  const putIn = async (layer: number, at: number) => {
    const wantedVoice = voiceOf(layer);
    const how = nextIn(layer, at);
    if (!(await tape.edit({ kind: 'note', how }))) return;
    say(`Added ${noteName(how.note)}. Undo takes it away`);
    // The deck can hear of the new sound of the piano a moment after the note.
    const voice = song.layers[layer]?.voice;
    if (how.kind === 'add' && wantedVoice && voice && !isSameVoice(voice, wantedVoice))
      await tape.edit({ kind: 'voice', layer, voice: wantedVoice, knob: null });
  };
  const takeOut = async (layer: number, at: number, here: readonly Note[]) => {
    const old = song.layers[layer];
    const span = { track: { kind: 'layer', layer }, from: at, to: at + STEP_TICKS } as const;
    if (!(await tape.edit({ kind: 'notes', how: { kind: 'takeAway', span } }))) return;
    if (old?.voice && song.layers[layer]?.notes.length === 0) {
      heard(old.voice, lastWith(old.voice) ?? here[0]?.note ?? MIDDLE_C);
      emptied = { ...placeOf(layer), voice: old.voice, name: layerName(old) };
    }
    say(
      here.length === 1 ? TAKEN : `${String(here.length)} notes taken out. Undo brings them back`,
    );
  };
  /** One after the other, so that a quick second touch takes out what the first one put in. */
  const toggleNote = (layer: number, at: number) =>
    inLayer(layer, async () => {
      if (tape.isBusy()) return;
      const here = notesOn(song.layers[layer]?.notes ?? [], at);
      await (here.length > 0 ? takeOut(layer, at, here) : putIn(layer, at));
    });
  const toggleHit = async (part: number, at: number) => {
    const isFilled = beatOf(song, part).some((one) => one.at === at);
    keep(part);
    if (await around.toggleHit(at, part)) say(isFilled ? TAKEN : ADDED);
  };

  const chosenLayer = $derived(line?.of.kind === 'layer' ? line.of.layer : undefined);
  const level = $derived(chosenLayer === undefined ? undefined : layering.rows[chosenLayer + 1]);
  const voice = $derived(chosenLayer === undefined ? undefined : voiceOf(chosenLayer));
  const hasSound = $derived(chosenLayer === undefined || voice !== undefined);
  const dials = $derived.by((): readonly Slider[] => {
    if (!level) return around.own();
    const own = voice ? around.slidersOf(voice).filter(({ knob }) => knob !== VOLUME_KNOB) : [];
    return level.isMove ? own : [...own, { ...loudnessSlider(level), knob: VOLUME_KNOB }];
  });
  const turnLayer = (layer: number, knob: number, next: (now: number) => number) =>
    inLayer(layer, async () => {
      const old = ownVoiceOf(layer);
      const now = old?.knobs[knob];
      if (!old || now === undefined) return;
      const turned = { ...old, knobs: old.knobs.with(knob, inRange(next(now))) };
      const empty = emptiedAt(layer);
      if (empty) emptied = { ...empty, voice: turned };
      else await tape.edit({ kind: 'voice', layer, voice: turned, knob });
    });
  const turnPart = (part: number, knob: number, next: (now: number) => number) => {
    const settings = around.parts()[part];
    if (!settings) return;
    const now = knob === VOLUME_KNOB ? settings.volume : (settings.knobs[knob] ?? 0);
    around.play(setKnob(part, knob, inRange(next(now))));
  };
  const turn = (knob: number, next: (now: number) => number) => {
    if (!hasSound) return;
    if (chosenLayer !== undefined && ownVoiceOf(chosenLayer))
      void turnLayer(chosenLayer, knob, next);
    else turnPart(partOf(line?.of), knob, next);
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
      if (tape.isBusy() || !(await tape.edit({ kind: 'newLayer' }))) return;
      emptied = undefined;
      await showNew({ kind: 'layer', layer: song.layers.findIndex(isWaiting) });
    });
  const addPad = (part: number) => {
    keep(part);
    return showNew({ kind: 'beat', part });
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
    openRow: () => {
      const of: Shown = line?.of ?? { kind: 'beat', part: around.selected() };
      const isMove = of.kind === 'layer' && Boolean(song.layers[of.layer]?.sweep);
      if (of.kind === 'layer') around.listing.show(of);
      if (isMove) around.go('layers');
      else around.go(of.kind === 'beat' ? 'beat' : 'steps');
      isFrom = true;
    },
    get isFrom() {
      return isFrom;
    },
    openSound: () => {
      if (line) choose(line.of);
      picksFor = chosenLayer === undefined ? undefined : placeOf(chosenLayer);
      around.go('sounds');
    },
    /** The row that gets the next sound that is picked for the piano. */
    get picksFor() {
      if (!picksFor || !isThere(picksFor) || around.selected() !== PIANO) return undefined;
      const { layer } = picksFor;
      return lines.find(({ of }) => of.kind === 'layer' && of.layer === layer)?.name;
    },
    picked: () => {
      const picked = around.parts()[PIANO];
      if (!picksFor || !picked || !isThere(picksFor)) return;
      const { layer } = picksFor;
      if (emptiedAt(layer)) emptied = undefined;
      void inLayer(layer, async () => {
        const now = song.layers[layer]?.voice;
        if (now && !isSameVoice(now, picked))
          await tape.edit({ kind: 'voice', layer, voice: picked, knob: null });
      });
    },
    startAdding: () => {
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
    went: (next: Side) => {
      isFrom = false;
      if (!PICKING.includes(next)) [isAdding, picksFor] = [false, undefined];
      if (next !== 'grid') return;
      const its = lines.find(({ of }) => of.kind === 'beat' && of.part === around.selected());
      const first = its ?? line;
      if (first) choose(first.of);
    },
    forget: () => {
      [stays, emptied, picksFor, played] = [NONE, undefined, undefined, {}];
    },
    /** The keys sound like the piano, but what they play is for the chosen row. */
    heard: (part: number, note: number) => {
      const isForRow = part === PIANO && side() === 'grid';
      heard((isForRow ? voice : undefined) ?? around.parts()[part], note);
    },
    hit: (part: number) => {
      const isIts = ({ of }: Line) =>
        of.kind === 'beat'
          ? of.part === part
          : voiceOf(of.layer) !== undefined &&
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
    /** A layer that gets that number later is another one. */
    forgetEmptied: () => {
      if (emptied && !emptiedAt(emptied.layer)) emptied = undefined;
    },
  };
};

export type Grid = ReturnType<typeof createGrid>;
