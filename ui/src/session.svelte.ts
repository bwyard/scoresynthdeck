import { createApart } from './apart.svelte';
import { createArranging, placeAt } from './arranging';
import { createBrowsing } from './browsing.svelte';
import type { Deck, Listeners, News as Told } from './deck';
import { effectBy, effectSliders, effectTo } from './effects';
import { createCoach } from './guiding.svelte';
import { createGrid, type Held } from './grid.svelte';
import { createDrawing } from './drawing.svelte';
import { createBeat } from './beat';
import { createBeating } from './beating.svelte';
import { beatOf, hitAt } from './hits';
import { type Slider, slidersOf, soundVolume, volumeIn } from './dials';
import { createDesk } from './desk.svelte';
import { createEasy } from './easy';
import { createFaders } from './faders';
import { createFingers } from './fingers';
import { createFavourites } from './favourites.svelte';
import {
  entryAt,
  further,
  isExactly,
  isSame,
  keptName,
  nameAt,
  type Place,
  placeOf,
  presetAt,
  samplePlace,
  type Shelf,
  shelfOf,
} from './ready';
import type { Group } from './types/Group';
import { type Command, isCommand } from './commands';
import { createButtons, type Store } from './buttons.svelte';
import type { Action } from './keyboard';
import { createGear } from './gear.svelte';
import { createCalm } from './calm.svelte';
import { createKeeping } from './keeping.svelte';
import { createLayering } from './layering.svelte';
import { createListing } from './listing.svelte';
import { createLights } from './lights.svelte';
import { createLooping } from './looping.svelte';
import { createLooks } from './looks.svelte';
import { createMainVolume } from './main-volume.svelte';
import { createMore, type Paged } from './more.svelte';
import { createMidi } from './midi.svelte';
import { createSharing } from './sharing.svelte';
import { type Before, isSameSound, keptAt, pickedNow, placeInMine } from './mine';
import { createMine } from './mine.svelte';
import { createMixer } from './mixer.svelte';
import { createMixing } from './mixing';
import { showsAllBut, type Unclear } from './off-screen';
import { inRange, isShown, MIDDLE_C, movedBy, movedTo, noteName } from './notes';
import { isStill, moveBy, movementSliders, moveTo, STILL } from './movement';
import { PIANO, setKnob, turned, VOLUME_KNOB } from './parts';
import { createHolding } from './holding';
import { type Arrow, isArrow, type Steering } from './steer';
import { isSameShape, PLAIN, shapeBy, shapeSliders, shapeTo } from './shape';
import { cutOf, SAMPLE, sampleName } from './samples';
import { createClickNotes } from './clicks.svelte';
import { createCapture } from './capture.svelte';
import { createChopping } from './chopping.svelte';
import { createSampling } from './sampling.svelte';
import { createViewing } from './viewing.svelte';
import { createPulling } from './pulling.svelte';
import { createRecent } from './recent.svelte';
import { createRepeating } from './repeating.svelte';
import { createReturning } from './returning.svelte';
import { createTalking } from './talking.svelte';
import { createRuler } from './ruler.svelte';
import { createShowing } from './showing.svelte';
import { TEMPO } from './song';
import { type News, newsText, type Said } from './news';
import { createTrying } from './trying.svelte';
import { createShow } from './show.svelte';
import { createStage } from './stage.svelte';
import { NO_STRIP } from './strip';
import { createTape } from './tape.svelte';
import { createSweeping } from './sweeping.svelte';
import { createTapping } from './tapping.svelte';
import { type Hand, thereminFor } from './theremin';
import type { Change } from './types/Change';
import type { DeckEvent } from './types/DeckEvent';
import type { Dressed } from './types/Dressed';
import type { Everything } from './types/Everything';
import type { Part } from './types/Part';
import type { Sound } from './types/Sound';
import type { Switch } from './types/Switch';

const POINTS = 512;
const PREVIEW = 500;
/** Who plays a sound that is only tried. */
const PREVIEW_HAND = 'preview';
/** The deck tells of a sound that is tried within this time. */
const TRIED = 150;
const LOOK_EVERY = 2000;
/** A press that is older than this waited for a window that hung. */
const LATE = 1000;
/** The notes a pad can have, from the lowest A to the highest C of a real piano. */
const PAD_NOTES = { least: 21, most: 108 } as const;

const FASTER = 5;

/** What is on the screen now. `pads` is where it begins. */
export type Side =
  | 'pads'
  | 'beat'
  | 'grid'
  | 'steps'
  | 'layers'
  | 'sweep'
  | 'loops'
  | 'pull'
  | 'sounds'
  | 'songs'
  | 'apart'
  | 'build'
  | 'settings'
  | 'help'
  | 'theremin'
  | 'easy'
  | 'groups'
  | 'mixer'
  | 'gear'
  | 'looks'
  | 'pad'
  | 'buttons'
  | 'news'
  | 'licences'
  | 'midi'
  | 'live'
  | 'show'
  | 'tapping'
  | 'shows'
  | 'clicks'
  | 'files'
  | 'record'
  | 'sample'
  | 'stops'
  | 'kits'
  | 'chop'
  | 'sampler'
  | 'menu';
/** What the first four knobs change on the main page. */
export type Turning = 'sound' | 'shape' | 'move' | 'effects';
/** Where the button Shape goes from here. From anywhere else it begins with the shape. */
const AFTER_SHAPE: Partial<Record<Turning, Turning>> = { shape: 'move', move: 'sound' };
const BEGIN = 'Play something!';
/** The same without what one part has. */
const without = <Value>(all: Readonly<Record<number, Value>>, part: number) =>
  Object.fromEntries(Object.entries(all).filter(([at]) => Number(at) !== part));
const SHAPING_SAYS: Partial<Record<Turning, string>> = {
  shape: 'Press again: let it move',
  move: 'Now turn up How much',
};

const canChooseLayer = (side: Side): side is 'grid' | 'mixer' =>
  side === 'grid' || side === 'mixer';

type Front = 'deck' | 'computer';

/** Everything the window knows and can do. The deck is given, so that a test can use another one. */
export const createSession = (given: Deck, store: Store, hidden?: readonly Unclear[]) => {
  const shows = showsAllBut(hidden);
  /** What somebody uses, for test sessions. It also sees whether a press asks anything of the deck. */
  const clicks = createClickNotes(
    given,
    () => side,
    () => tape.playing || tape.recording || tape.listening,
  );
  const deck = clicks.watched;
  let sounds = $state.raw<readonly Sound[]>([]);
  /** What the knobs do while a sample plays. */
  let sampler = $state.raw<Sound | null>(null);
  let groups = $state.raw<readonly Group[]>([]);
  /** What can be turned off, so that a part of the sounds does not show. */
  let switches = $state.raw<readonly Switch[]>([]);
  let parts = $state.raw<readonly Part[]>([]);
  /** Which front page it needs. Nobody knows until the deck has answered. */
  let front = $state<Front | undefined>();
  let selected = $state(PIANO);
  let lowest = $state(48);
  /** The last note that was heard of a part. That is what goes on a step of the beat. */
  let heardNotes = $state.raw<Readonly<Record<number, number>>>({ [PIANO]: MIDDLE_C });
  let side = $state<Side>('pads');
  let said = $state.raw<Said>({ text: BEGIN });
  /** What somebody has to know until it is over, whatever else happens. */
  let trouble = $state<string | null>(null);
  let keyboards = $state.raw<readonly string[]>([]);
  let wave = $state.raw<readonly number[]>(Array<number>(POINTS).fill(0));
  let isOneSound = $state(false);
  let steering: Steering | undefined;
  let previewEnd: ReturnType<typeof setTimeout> | undefined;

  const part = $derived(parts[selected]);
  const sound = $derived(
    part?.sound === SAMPLE ? (sampler ?? undefined) : part && sounds[part.sound],
  );

  const say = (next: string) => {
    said = { text: next, during: lasting };
  };
  /** Does it, and says in words why it could not. */
  const orSay = async (what: string, act: () => unknown) => {
    try {
      await act();
    } catch (problem) {
      say(`${what}: ${String(problem)}`);
    }
  };
  /** The place in the order that was chosen last. */
  let workingAt = $state(0);
  const tape = createTape(deck, {
    say,
    chosen: () => placeAt(tape.song, workingAt),
    onfirst: () => {
      looping.begin();
    },
    begun: () => {
      mixer.leave();
    },
  });
  const wear = (dressed: Dressed) => {
    ({ parts } = dressed);
    tape.show(dressed.song);
  };
  const stage = createStage({ deck, say, wear });
  const looping = createLooping({
    tape,
    layer: () => layering.loop,
    isLocked: () => stage.isLocked,
    say,
  });
  const concert = createShow({
    deck,
    tape,
    say,
    take: (all) => {
      take(all);
    },
    wear,
    onend: () => {
      stage.show({ isLive: false });
    },
  });
  /** What goes on now. It is said until it is over, before what was said last. */
  const lasting = $derived(trouble ?? tape.waitingText ?? concert.waitingText);
  const news: News = $derived({ said, lasting });
  const sampling = createSampling({
    deck,
    song: () => tape.song,
    parts: () => parts,
    selected: () => selected,
    say,
    wear,
    wearKit: (open) => wearKit(open),
  });
  const capture = createCapture({
    deck,
    selected: () => selected,
    say,
    wear,
    look: sampling.look,
  });

  const favourites = createFavourites(store);
  const calm = createCalm(store);
  const recent = createRecent(store);
  const showing = createShowing({
    store,
    switches: () => switches,
    isLocked: () => stage.isLocked,
    say,
  });
  const ruler = createRuler(store);
  const desk = createDesk(store);
  const trying = createTrying(store);
  const mine = createMine({
    deck,
    selected: () => selected,
    name: () => nameFor(selected),
    playing: () => keptAt(shelf, aimed),
    doing: sampling.doing,
    say,
    wear,
    onkept: ({ id }, at) => {
      wasBefore = { ...wasBefore, [at]: undefined };
      picked = { ...picked, [at]: { list: 'mine', at: id } };
    },
  });
  const stock: Shelf = $derived(
    shelfOf({ groups, sounds, switches, samples: sampling.own, mine: mine.list }),
  );
  const shelf: Shelf = $derived({
    ...stock,
    favourites: favourites.placesOn(stock),
    recent: recent.placesOn(stock),
    off: showing.off,
  });
  /** What was picked for each part. Turning a knob does not change where it came from. */
  let picked = $state.raw<Readonly<Record<number, Place>>>({});
  /** What each part played before it got a kept sound or one of a kit, because Undo brings that back. */
  let wasBefore = $state.raw<Readonly<Record<number, Before | undefined>>>({});
  const pickedFor = (at: number) => pickedNow(shelf, parts[at], picked[at], wasBefore[at]);
  const pickAt = (at: number, next: Place) => {
    const [old, now] = [wasBefore[at], parts[at]];
    // When both sound the same, it is called after the last one.
    if (old && now && isSameSound(old.part, now)) wasBefore = without(wasBefore, at);
    picked = { ...picked, [at]: next };
    recent.chose(shelf, at, next);
  };
  const giveSound = (at: number, { part, place, before }: Held) => {
    parts = parts.with(at, part);
    picked = place ? { ...picked, [at]: place } : without(picked, at);
    wasBefore = { ...wasBefore, [at]: before };
  };
  /** Gives many parts other sounds. Nobody picked those, so they are only called after what they are exactly. */
  const wearKit = async (open: () => ReturnType<Deck['openKit']>) => {
    const old = parts.map((part, at): Before => ({ part, place: pickedFor(at) }));
    const [dressed, news] = await open();
    wear(dressed);
    const others = old.flatMap((before, at) =>
      parts[at] && isSameSound(before.part, parts[at]) ? [] : [[at, before] as const],
    );
    wasBefore = { ...wasBefore, ...Object.fromEntries(others) };
    picked = others.reduce((all, [at]) => without(all, at), picked);
    return news;
  };
  const placeFor = (at: number): Place | undefined => {
    const settings = parts[at];
    const from = pickedFor(at);
    if (from?.list === 'mine') return from;
    return samplePlace(settings) ?? from ?? (settings && placeOf(shelf, settings));
  };
  /** Whether a part still sounds exactly like the ready-made or kept sound it came from. */
  const isAsMade = (at: number) => {
    const settings = parts[at];
    const place = placeFor(at);
    const kept = keptAt(shelf, place)?.part;
    if (settings && kept) return isSameSound(kept, settings);
    const preset = place && presetAt(shelf, place);
    return Boolean(settings && preset && isExactly(shelf, settings, preset));
  };
  /** The sound that a part is called after. */
  const calledFor = (at: number): Place | undefined => {
    const settings = parts[at];
    const isKnown = [pickedFor(at), cutOf(settings)].some(Boolean) || isAsMade(at);
    return isKnown ? placeFor(at) : settings && { list: 'own', at: settings.sound };
  };
  const nameFor = (at: number) => {
    const called = calledFor(at);
    const sample = called?.list === 'mine' ? undefined : sampleName(parts[at], tape.song.samples);
    return sample ?? (called && nameAt(shelf, called));
  };
  /** What tells a pad from every other one: with its note when another pad has the same name. */
  const padName = (at: number) => {
    const name = nameFor(at) ?? '';
    const isTwin = parts.some(
      (_, other) => other !== PIANO && other !== at && nameFor(other) === name,
    );
    return at !== PIANO && isTwin ? `${name} ${noteName(parts[at]?.note ?? MIDDLE_C)}` : name;
  };
  /** Whether somebody changed anything about a sound that was not kept. */
  const isTurned = () => {
    const isOff = pickedFor(selected) && place?.list === 'ready' && !isAsMade(selected);
    const made = (called && presetAt(shelf, called)?.shape) ?? PLAIN;
    const isShaped = part && !isSameShape(part.shape, made);
    const isMoving = part && !isStill(part.movement);
    return [isOff, isShaped, isMoving].some(Boolean);
  };
  /** The switches of everything somebody has, which a new version may not turn off. */
  const switchesUsed = async () => {
    const synths = await deck.synthsUsed();
    const liked = (shelf.favourites ?? []).map((one) => entryAt(shelf, one)?.switchId);
    return [...synths.map((synth) => sounds[synth]?.switchId), ...liked].filter(
      (id) => typeof id === 'string',
    );
  };
  const place = $derived(placeFor(selected));
  const called = $derived(calledFor(selected));
  /** What was chosen last for a part, until the deck has given it that. */
  let aims = $state.raw<Readonly<Record<number, Place>>>({});
  const aimed = $derived(aims[selected] ?? place);

  /** The way back to what each part had when somebody began to look for another sound. */
  const returning = createReturning({
    deck,
    song: () => tape.song,
    selected: () => selected,
    parts: () => parts,
    isLooking: () => side === 'sounds',
    now: (at) => ({ name: nameFor(at), place: picked[at], before: wasBefore[at] }),
    isBusy: () => sampling.isBusy,
    doing: sampling.doing,
    wear,
    onback: (at, had) => {
      giveSound(at, had);
      recent.took(at);
      tryOut();
    },
  });
  const viewing = createViewing(deck);
  const chopping = createChopping({
    deck,
    sampling,
    parts: () => parts,
    selected: () => selected,
    say,
  });
  const drawing = createDrawing(deck, tape);
  const lights = createLights();
  const repeating = createRepeating({ deck, say });
  const talking = createTalking(deck);
  const beating = createBeating(tape);
  const fingers = createFingers((event, by) => {
    // A note never goes to the part the keys played before.
    tellKeys();
    const isTrying = by === PREVIEW_HAND && (repeating.isOn || talking.isOn);
    (isTrying ? deck.playOnce : deck.play)(event);
  });
  const buttons = createButtons(store, (jobs) => {
    deck.buttonsDo(Object.entries(jobs));
  });
  const looks = createLooks(store);
  const coach = createCoach();

  /** While the beat is open, the piano keys play the sound that is chosen there. */
  const keysPart = $derived.by(() => {
    if (side === 'beat') return selected;
    if (side === 'grid') return grid.keysPart;
    return side === 'steps' ? listing.writing.keysPart : PIANO;
  });
  let toldKeys = PIANO;
  const tellKeys = () => {
    if (keysPart === toldKeys) return;
    toldKeys = keysPart;
    deck.keysPlay(keysPart);
  };
  /** What a new speaker has to know, because it is not in the song. */
  const tellAgain = () => {
    deck.click(tape.clicking);
    repeating.tell();
    talking.tell();
    deck.keysPlay(keysPart);
    toldKeys = keysPart;
  };
  const gear = createGear({ deck, say, before: () => tape.stop(), after: tellAgain });
  const noteFor = (at: number) => heardNotes[at] ?? parts[at]?.note ?? MIDDLE_C;
  const hear = (at: number, note: number) => {
    heardNotes = { ...heardNotes, [at]: note };
  };
  /** Puts a sound in the beat at this moment of the bar, or takes it away. The knobs are for that sound then. */
  const toggleHit = (at: number, of = selected) => {
    selected = of;
    const isFilled = beatOf(tape.song, of).some((one) => one.at === at);
    return tape.edit(hitAt(of, at, isFilled ? null : noteFor(of)));
  };
  const hitPad = (by: string, pad: number) => {
    const note = parts[pad]?.note;
    if (note !== undefined) fingers.press(by, pad, note);
  };
  /** Picks a row of the beat, and lets it be heard with what the next step gets. */
  const hitRow = (by: string, row: number) => {
    selected = row;
    fingers.press(by, row, noteFor(row));
  };
  const hitKey = (by: string, note: number) => {
    fingers.press(by, PIANO, note);
  };

  /** A sound that is only tried is not something that somebody plays. */
  let tried: { readonly part: number; readonly at: number } | undefined;
  const preview = () => {
    tried = { part: selected, at: performance.now() };
    fingers.press(PREVIEW_HAND, selected, noteFor(selected));
    clearTimeout(previewEnd);
    previewEnd = setTimeout(() => {
      fingers.letGo(PREVIEW_HAND);
    }, PREVIEW);
  };
  const tryOut = () => {
    if (!tape.recording || tape.paused) preview();
  };
  const useSample = async (at: number, next: Place) => {
    await sampling.use(next.at, at);
    pickAt(at, next);
  };
  const useMine = async (at: number, next: Place) => {
    const kept = mine.list.find(({ id }) => id === next.at);
    const before = parts[at] && { part: parts[at], place: pickedFor(at) };
    await mine.use(next.at, at);
    const isOther = before && kept?.part && !isSameSound(before.part, kept.part);
    wasBefore = { ...wasBefore, [at]: isOther ? before : undefined };
    picked = { ...picked, [at]: next };
    recent.chose(shelf, at, next);
  };
  const useReady = (at: number, next: Place) => {
    const part = parts[at];
    const preset = presetAt(shelf, next);
    // The deck says the same a moment later. Until then the screen would call it changed.
    if (part) {
      const { sound = next.at, knobs = part.knobs, shape = part.shape } = preset ?? {};
      const movement = preset ? STILL : part.movement;
      parts = parts.with(at, { ...part, sound, knobs, shape, movement });
    }
    pickAt(at, next);
    deck.play(
      preset
        ? {
            kind: 'ready',
            part: at,
            sound: preset.sound,
            knobs: preset.knobs,
            shape: preset.shape,
          }
        : { kind: 'sound', part: at, sound: next.at },
    );
  };
  const USES = { ready: useReady, own: useReady, sample: useSample, mine: useMine } as const;
  /** Gives it to the part after what the deck still does. What somebody passed on the way is left out. */
  const useInTurn = async (next: Place) => {
    const at = selected;
    const aim = { ...next };
    aims = { ...aims, [at]: aim };
    const isWanted = () => aims[at] === aim;
    const isUsed = await sampling.doing('Not used', async () => {
      if (isWanted()) await USES[next.list](at, next);
    });
    if (!isWanted()) return;
    aims = without(aims, at);
    if (isUsed && selected === at) tryOut();
  };
  const isReadyMade = ({ list }: Place) => list === 'ready' || list === 'own';
  /** Changes the sound, and plays it once unless that would end up in the recording. */
  const choose = (next: Place) => {
    fingers.letGo(PREVIEW_HAND);
    mine.forget();
    const damaged = mine.list.find(({ id }) => next.list === 'mine' && id === next.at);
    if (damaged?.problem) {
      mine.pointAt(damaged.id);
      say(`${keptName(damaged)} can't be used: ${damaged.problem}`);
      return;
    }
    returning.remember();
    if (sampling.isBusy || !isReadyMade(next)) {
      void useInTurn(next);
      return;
    }
    useReady(selected, next);
    tryOut();
  };
  /** Goes on in the list the sound came from. */
  const pick = (by: number) => {
    if (aimed) choose(further(shelf, aimed, by));
  };
  const browsing = createBrowsing({
    shelf: () => shelf,
    selected: () => selected,
    place: () => aimed,
    name: () => nameFor(selected),
    choose,
  });
  const beat = createBeat({
    selected: () => selected,
    parts: () => parts.length,
    name: padName,
    browsing,
    choose: (next) => {
      hearPart(next);
    },
  });
  const easy = createEasy({ easy: () => tape.song.easy, edit: tape.edit });
  const listing = createListing({
    tape,
    selected: () => selected,
    parts: () => parts.length,
    name: padName,
    soundOf: nameFor,
    noteFor,
    hear: deck.hear,
    place: () => arranging.at,
    shows,
    say,
  });
  const paged: Partial<Record<Side, Paged>> = { steps: listing };
  const more = createMore(() => paged[side]);
  const layering = createLayering({ tape, say });
  const pianoNow = (): Held | undefined => {
    const now = parts[PIANO];
    return now && { part: now, place: picked[PIANO], before: wasBefore[PIANO] };
  };
  const showOnPiano = (held: Held) => {
    giveSound(PIANO, held);
  };
  const wearOnPiano = (held: Held) => {
    const now = parts[PIANO];
    if (!now) return;
    const { volume, strip = NO_STRIP } = now;
    const part = { ...held.part, volume, strip };
    giveSound(PIANO, { ...held, part });
    deck.play({ kind: 'part', part: PIANO, to: part });
  };
  const grid = createGrid({
    tape,
    layering,
    listing,
    side: () => side,
    parts: () => parts,
    selected: () => selected,
    select: (next) => {
      selected = next;
    },
    name: padName,
    toggleHit,
    own: () => own,
    play: deck.play,
    piano: { now: pianoNow, set: showOnPiano, wear: wearOnPiano },
    go: (next) => show(next),
    say,
  });
  const sweeping = createSweeping({
    tape,
    layering,
    say,
    leave: () => {
      turnTheScreenTo('layers');
    },
  });
  const keeping = createKeeping({ deck, tape, layering, say });
  const tapping = createTapping({ deck, say });
  const pulling = createPulling({ deck, tape, layering, say });
  const apart = createApart({ deck, say, look: tape.look });
  const mainVolume = createMainVolume(deck);
  const midi = createMidi(deck, say);
  const sharing = createSharing(deck, say);
  const mixing = createMixing({ song: () => tape.song, edit: tape.edit });
  const mixer = createMixer({
    deck,
    tape,
    parts: () => parts,
    selected: () => selected,
    select: (next) => {
      selected = next;
    },
    name: padName,
    say,
  });
  const faders = createFaders({
    soundVolume: {
      get dial() {
        return canChooseLayer(side) ? volumeIn(choosers[side].dials) : soundVolume(part);
      },
      turnTo: (value) => {
        if (canChooseLayer(side)) choosers[side].turnTo(VOLUME_KNOB, value);
        else deck.play(setKnob(selected, VOLUME_KNOB, value));
      },
    },
    mainVolume,
    mixing,
    say,
  });
  const arranging = createArranging({
    tape,
    chosen: () => workingAt,
    isNaming: () => more.box === 'name',
    choose: (next) => {
      const isOther = next !== workingAt;
      workingAt = next;
      if (isOther) void tape.follow();
    },
  });
  const choosers = {
    sounds: browsing,
    beat,
    easy,
    groups: mixing,
    mixer,
    build: arranging,
    grid,
    steps: listing,
    layers: layering,
    sweep: sweeping,
    chop: chopping,
    loops: keeping,
    pull: pulling,
  } as const;
  const canChoose = (page: Side): page is keyof typeof choosers => Object.hasOwn(choosers, page);
  /** On these pages the knobs choose something. On the others they change the sound. */
  const choosing = $derived(canChoose(side) ? choosers[side] : undefined);
  let turning = $state<Turning>('sound');
  /** Only on the main page, where the buttons for it are. */
  const turningNow = $derived(side === 'pads' ? turning : 'sound');
  const ownDials: Readonly<Record<Turning, () => readonly Slider[]>> = {
    sound: () => slidersOf(sound, part),
    shape: () => [...shapeSliders(part), soundVolume(part)],
    move: () => [...movementSliders(part, sound), soundVolume(part)],
    effects: () => [...effectSliders(tape.song.effects), soundVolume(part)],
  };
  const own = $derived(ownDials[turningNow]());
  /** Turns a knob of the effects, and says whether it was one. */
  const tookEffect = (change: Change | undefined) => {
    if (turningNow !== 'effects' || !change) return false;
    void tape.edit(change);
    return true;
  };
  /** What a knob does to the sound itself, when it is not only turned. */
  const shapedTo = (knob: number, value: number) => {
    if (turningNow === 'shape') return shapeTo(selected, knob, value);
    return turningNow === 'move' ? moveTo(selected, knob, value) : undefined;
  };
  const shapedBy = (settings: Part, knob: number, clicks: number) => {
    if (turningNow === 'shape') return shapeBy(selected, settings, knob, clicks);
    return turningNow === 'move' ? moveBy(selected, settings, knob, clicks) : undefined;
  };
  /** What every knob does now. */
  const dials = $derived.by(() => {
    if (side === 'theremin') return [];
    if (canChooseLayer(side)) return choosers[side].dials;
    return choosing ? [...choosing.dials, soundVolume(part)] : own;
  });
  const chooserFor = (knob: number) =>
    knob === VOLUME_KNOB && !canChooseLayer(side) ? undefined : choosing;
  const turnTo = (knob: number, value: number) => {
    if (side === 'theremin') return;
    const chooser = chooserFor(knob);
    if (chooser) chooser.turnTo(knob, value);
    else if (!tookEffect(effectTo(knob, value)))
      deck.play(shapedTo(knob, value) ?? setKnob(selected, knob, value));
  };
  const turnBy = (knob: number, clicks: number) => {
    if (side === 'theremin') return;
    const chooser = chooserFor(knob);
    if (chooser) chooser.turnBy(knob, clicks);
    else if (part && !tookEffect(effectBy(tape.song.effects, knob, clicks)))
      deck.play(shapedBy(part, knob, clicks) ?? turned(selected, part, knob, clicks));
  };
  const moveKeys = (octaves: number) => {
    lowest = movedBy(lowest, octaves);
  };
  /** Picks a part and lets it be heard, unless that would end up in the recording. */
  const hearPart = (at: number) => {
    fingers.letGo(PREVIEW_HAND);
    selected = at;
    tryOut();
  };
  const tunePad = (pad: number, by: number) => {
    const settings = parts[pad];
    if (!settings) return;
    const note = inRange(settings.note + by, PAD_NOTES.least, PAD_NOTES.most);
    deck.play({ kind: 'tune', part: pad, note });
    // The deck says the same a moment later.
    parts = parts.with(pad, { ...settings, note });
    hear(pad, note);
    hearPart(pad);
  };
  /** Ends what nobody can see any more once this page opens, or something over the whole screen. */
  const endUnseen = (next?: Side) => {
    if (next !== 'gear') void gear.close();
    // Nobody is recorded without seeing it.
    if (next !== 'record') void capture.finish();
    if (next !== 'steps') listing.leave();
    if (next !== 'loops') keeping.leave();
    if (next !== 'mixer') mixer.leave();
    if (next !== 'midi') midi.close();
    looping.leave();
    more.close();
  };
  const turnTheScreenTo = (next: Side) => {
    endUnseen(next);
    mine.forget();
    returning.forget();
    recent.renew();
    grid.went(next);
    side = next;
    if (next === 'beat') browsing.goHome();
  };
  /** What is looked up when a page opens, because it can be different every time. */
  const LOOKS: Partial<Record<Side, () => Promise<unknown>>> = {
    sounds: () => Promise.all([mine.look(), sampling.look()]),
    songs: () => tape.look(),
    show: () => concert.look(),
    loops: () => keeping.look(),
    gear: () => gear.look(),
    settings: () => Promise.all([gear.look(), concert.look()]),
    midi: () => Promise.all([midi.look(), sharing.look()]),
    clicks: () => clicks.look(),
    files: () => sampling.openFiles(),
    kits: () => sampling.lookAtKits(),
  };
  const show = async (next: Side) => {
    turnTheScreenTo(side === next ? 'pads' : next);
    if (side === 'sounds') browsing.goHome();
    await orSay("The list can't be read", () => LOOKS[side]?.());
  };
  const speedUp = (by: number) =>
    tape.edit({
      kind: 'tempo',
      tempo: inRange(tape.song.tempo + by, TEMPO.least, TEMPO.most),
    });
  const save = async () => {
    await tape.save();
    await tape.look();
  };
  /** A song does not say which kept sounds it has, but it plays them exactly. */
  const callAfterMine = () => {
    const kept = parts.flatMap((settings, at) => {
      const from = placeInMine(shelf, settings);
      return from ? [[at, from] as const] : [];
    });
    picked = { ...picked, ...Object.fromEntries(kept) };
  };
  const take = (all: Everything) => {
    ({ sounds, sampler, groups, switches, parts } = all);
    returning.forget();
    recent.renew();
    grid.forget();
    mixer.leave();
    front = all.device ? 'deck' : 'computer';
    mainVolume.show(all.volume);
    trouble = all.trouble;
    stage.show(all.stage);
    // Such a sound keeps its name when a knob is turned.
    heardNotes = { [PIANO]: MIDDLE_C };
    [picked, wasBefore, aims] = [{}, {}, {}];
    picked = Object.fromEntries(
      parts.flatMap((settings, at) => (isAsMade(at) ? [[at, placeOf(shelf, settings)]] : [])),
    );
    callAfterMine();
    tape.show(all.song);
  };

  const isCutting = () => side === 'chop' && chopping.canUndo;
  const commands: Readonly<Record<Command, () => unknown>> = {
    play: tape.togglePlay,
    record: () => {
      looping.leave();
      listing.hearing.hearAll();
      return tape.toggleRecord();
    },
    pause: tape.togglePause,
    microphone: () => {
      listing.hearing.hearAll();
      return tape.toggleMicrophone();
    },
    click: tape.toggleClick,
    // While a sample is cut, that is what somebody wants back.
    undo: () => {
      if (!isCutting()) return listing.writing.undo();
      chopping.undo();
      return undefined;
    },
    sounds: () => show('sounds'),
    beat: () => show('grid'),
    songs: () => show('songs'),
    build: () => show('build'),
    settings: () => show('settings'),
    help: () => show('help'),
    theremin: () => show('theremin'),
    easy: () => show('easy'),
    repeat: repeating.toggle,
    save,
    slower: () => speedUp(-FASTER),
    faster: () => speedUp(FASTER),
    back: () => {
      turnTheScreenTo('pads');
    },
    octaveDown: () => {
      moveKeys(-1);
    },
    octaveUp: () => {
      moveKeys(1);
    },
    previousSound: () => {
      pick(-1);
    },
    nextSound: () => {
      pick(1);
    },
    nextPart: arranging.pickNext,
    nextSong: concert.next,
    panic: stage.panic,
  };
  const step = (arrow: Arrow) => {
    clicks.steering(arrow, false, () => steering?.step(arrow));
  };
  const arrows = createHolding<Arrow>(step, (arrow) => {
    if (arrow === 'left' || arrow === 'right') return;
    clicks.steering(arrow, true, () => {
      const group = steering?.jump(arrow);
      if (group !== undefined) say(group);
    });
  });
  /** Left and right have nothing to wait for, but never go before what is still down. */
  const pressArrow = (arrow: Arrow) => {
    if (arrow !== 'left' && arrow !== 'right') {
      arrows.press(arrow);
      return;
    }
    arrows.finish();
    step(arrow);
  };
  const run = (command: Command) => orSay('That did not work', commands[command]);
  const pressButton = (button: string) => {
    if (isArrow(button)) step(button);
    const job = buttons.jobOf(button);
    if (job) void run(job);
  };
  /** What begins with these when it is not going on yet. */
  const GOING: Partial<Record<Command, () => boolean>> = {
    play: () => tape.playing,
    record: () => tape.recording,
    microphone: () => tape.listening,
  };
  /** Does what a real button or pedal asks for. */
  const obey = (command: Command, at = Date.now()) => {
    if (command === 'panic') {
      // The deck did it at once, without waiting for the window.
      say('Quiet. The beat goes on');
      return;
    }
    const isLate = Date.now() - at > LATE;
    if (isLate && GOING[command]?.() === false) {
      say('The screen was too slow for that. Press it again');
      return;
    }
    void run(command);
  };
  /** On the panel, which also says when a button is let go. */
  const pressed = (button: string, at?: number) => {
    if (isArrow(button)) pressArrow(button);
    const job = buttons.jobOf(button);
    if (!job) return;
    arrows.finish();
    clicks.fromMidi(job);
    obey(job, at);
  };

  /** Whether it is the sound that was tried just now, and not a key. */
  const isTriedOn = (at: number) => at === tried?.part && performance.now() - tried.at < TRIED;
  const isTried = (event: DeckEvent) => event.kind === 'noteOn' && isTriedOn(event.part);
  const played = (at: number, note: number) => {
    if (!isTriedOn(at)) grid.heard(at, note);
  };
  const follow = (event: DeckEvent) => {
    lights.follow(event);
    if (!isTried(event)) listing.writing.heard(event);
    // The keys say so themselves. An arpeggio goes on while somebody hits a pad.
    if (event.kind !== 'noteOn' || event.part === PIANO) return;
    if (side === 'grid') grid.hit(event.part);
    else selected = event.part;
    hear(event.part, event.note);
    played(event.part, event.note);
  };
  /**
   * A MIDI keyboard never says that its octave buttons were pressed. Its next key does. With more keys than the
   * screen has, two hands would move it back and forth, so it stays where it shows a key that is down.
   */
  const showKey = (note: number) => {
    const holds = lights.held(keysPart).some((held) => held !== note && isShown(lowest, held));
    if (!holds) lowest = movedTo(lowest, note);
  };
  const followKey = (note: number) => {
    showKey(note);
    // In the beat the keys play the chosen sound. On the other pages they are the piano.
    if (keysPart === PIANO) selected = PIANO;
    if (selected !== PIANO) return;
    hear(PIANO, note);
    played(PIANO, note);
  };
  const touched = (control: Told['control']) => {
    if (control.kind === 'lowest') lowest = control.note;
    if (control.kind === 'press') pressed(control.button, control.at);
    if (control.kind === 'release' && isArrow(control.button)) arrows.letGo(control.button);
    if (control.kind === 'turn') {
      clicks.fromMidi('Knobs');
      turnBy(control.knob, control.by);
    }
    if (control.kind === 'do' && isCommand(control.command)) {
      clicks.fromMidi(control.command);
      obey(control.command, control.at);
    }
  };

  /** Nothing plays any more, and nobody asked for that. */
  const standStill = async (why: string) => {
    keeping.hasStopped();
    await tape.stop();
    say(why);
  };

  const listeners: Listeners = {
    live: follow,
    key: followKey,
    parts: (next) => {
      parts = next;
      grid.told();
    },
    song: tape.show,
    control: touched,
    loop: ([to, note]) => {
      lights.flash(to, note);
    },
    step: (step) => {
      tape.moveTo(step);
      looping.moveTo(step);
    },
    place: tape.reach,
    waiting: tape.wait,
    arrived: (place) => {
      workingAt = place;
    },
    end: tape.end,
    show: concert.shown,
    changed: (name) => {
      mixer.leave();
      void concert.changed(name);
    },
    skipped: concert.skipped,
    tapped: tapping.tapped,
    apart: apart.reach,
    microphone: tape.heard,
    loudness: gear.hear,
    sampling: capture.hear,
    volume: mainVolume.show,
    midi: midi.show,
    beat: sharing.show,
    led: (how) => {
      keeping.hasStopped();
      void tape.led(how);
    },
    trouble: (next) => {
      trouble = next;
    },
    lost: (problem) => {
      if (problem === null) {
        tellAgain();
        void gear.look();
        say('The sound is back');
        return;
      }
      void standStill(`No sound: ${problem}`);
    },
    stopped: (problem) => {
      void standStill(problem === null ? 'The song has stopped' : `No sound: ${problem}`);
    },
    pen: drawing.press,
    drawing: (more) => {
      wave = [...wave, ...more].slice(-POINTS);
    },
  };

  return {
    tape,
    /** How long the loop is. */
    looping,
    /** The box over a page with what is needed less often. */
    more,
    /** What somebody wants to see on the calm pages, and which hints are not needed any more. */
    calm,
    shows,
    get showsOthers() {
      return shows('Show them on the steps') && calm.has('other sounds');
    },
    /** What makes it safe to play for others. */
    stage,
    /** The songs of a show. */
    concert,
    /** The tempo, tapped or pushed. */
    tapping,
    /** Own samples and drum kits. */
    sampling,
    /** Sounds that somebody changed and kept. */
    mine,
    /** Which synths show their sounds. */
    showing,
    /** The sound a part had before somebody looked for another one. */
    returning,
    /** A recording for a pad. */
    capture,
    /** The lines that cut a sample into pieces. */
    chopping,
    /** What is seen of the waveform of a sample. */
    viewing,
    /** Lines for the theremin. */
    drawing,
    lights,
    fingers,
    buttons,
    /** The speaker and the microphone. */
    gear,
    /** The colours and the size of everything. */
    looks,
    /** Plays a note, to hear where the sound comes from. */
    hearSpeaker: () => {
      hearPart(PIANO);
    },
    hearPart,
    tunePad,
    /** How large a millimetre is on this monitor. */
    ruler,
    /** Which page the computer shows. */
    desk,
    /** Which layout and size of the deck are shown. */
    trying,
    coach,
    /** What somebody uses, for test sessions. */
    clicks,
    commands,
    pressButton,
    get sounds() {
      return sounds;
    },
    /** Every sound there is to pick from. */
    get shelf() {
      return shelf;
    },
    /** Where the sound of the chosen part came from. */
    get place() {
      return aimed;
    },
    /** The groups of sounds, and which one is open. */
    browsing,
    /** The order of the parts. */
    arranging,
    /** What makes the piano keys easier to play. */
    easy,
    /** Whether what is held plays again by itself. */
    repeating,
    talking,
    beating,
    grid,
    /** The list of steps, where every note can be changed. */
    listing,
    /** How loud every layer of the open part is, and the beat. */
    layering,
    sweeping,
    /** What was played early or late, brought into time. */
    pulling,
    /** Loops that are kept for other songs. */
    keeping,
    /** Sound files of every layer. */
    apart,
    /** The volume of everything. */
    mainVolume,
    /** What the knobs and pedals of MIDI devices do. */
    midi,
    /** The beat that other MIDI devices share with the deck. */
    sharing,
    /** The two groups of sounds and their sliders. */
    mixing,
    /** Every sound with its sliders. */
    mixer,
    /** The sliders beside the screen. */
    faders,
    get dials() {
      return dials;
    },
    /** Whether Undo has something to take back here. */
    get canUndo() {
      return isCutting() || tape.song.canUndo;
    },
    get isFavourite() {
      return Boolean(shelf.favourites?.some((favourite) => isSame(favourite, called)));
    },
    toggleFavourite: () => {
      if (called) favourites.toggle(shelf, called);
    },
    /** What the knobs change on the main page: the sound, its shape, its movement, or the effects of the song. */
    get turning() {
      return turning;
    },
    /** First the shape, then the movement, and then the sound again. */
    nextShaping: () => {
      turning = AFTER_SHAPE[turning] ?? 'shape';
      say(SHAPING_SAYS[turning] ?? BEGIN);
    },
    toggleEffects: () => {
      turning = turning === 'effects' ? 'sound' : 'effects';
      say(turning === 'effects' ? 'Delay and reverb for the whole song' : BEGIN);
    },
    /** Whether a knob was turned since a ready-made sound was picked. */
    get isChanged() {
      if (called?.list === 'mine') return !isAsMade(selected);
      return isTurned();
    },
    nameFor,
    padName,
    /** Whose beats can be made. */
    get beatParts() {
      return parts.map((_, at) => at);
    },
    /** The part the piano keys play now. */
    get keysPart() {
      return keysPart;
    },
    /** The note the next step gets, when it is not simply the one of the pad. */
    get stepNote() {
      const note = noteFor(selected);
      return selected !== PIANO && note === part?.note ? undefined : note;
    },
    /** What a touch on a step does, in words. */
    get stepText() {
      const note = noteFor(selected);
      const isOwn = selected !== PIANO && note === part?.note;
      return isOwn ? 'Touch a step to add it' : `Touch a step to add ${noteName(note)}`;
    },
    /** Whether the beat shows one sound, or all of them where there is room. */
    get isOneSound() {
      return isOneSound;
    },
    showOneSound: (next: boolean) => {
      isOneSound = next;
    },
    /** The names of the sounds that Previous and Next go to. */
    get beside() {
      return aimed && [-1, 1].map((by) => nameAt(shelf, further(shelf, aimed, by)));
    },
    get parts() {
      return parts;
    },
    get front() {
      return front;
    },
    get device() {
      return front === 'deck';
    },
    get selected() {
      return selected;
    },
    get lowest() {
      return lowest;
    },
    get side() {
      return side;
    },
    get news() {
      return news;
    },
    get message() {
      return newsText(news);
    },
    get keyboards() {
      return keyboards;
    },
    get wave() {
      return wave;
    },
    /** Sends the arrows to a screen, until the function it gives back is called. */
    steerWith: (screen: Steering) => {
      steering = screen;
      return () => {
        steering = undefined;
      };
    },
    /** An arrow or OK while a finger is on it. */
    arrows: { press: pressArrow, letGo: arrows.letGo, forget: arrows.forget },
    hitPad,
    hitRow,
    hitKey,
    /** Moves a finger that already plays the piano to another key. */
    slide: (by: string, note: number) => {
      if (fingers.partOf(by) === PIANO) hitKey(by, note);
    },
    choose,
    show,
    endUnseen,
    turnTo,
    toggleHit,
    /** Plays the theremin where a hand is. Without a hand it lets go. */
    theremin: (hand: Hand | undefined) => {
      deck.play(thereminFor(hand));
    },
    open: async (name: string) => {
      const all = await tape.open(name);
      if (!all) return;
      take(all);
      turnTheScreenTo('pads');
    },
    act: (by: string, action: Action) => {
      if (action.kind === 'key') hitKey(by, lowest + action.above);
      if (action.kind === 'pad') hitPad(by, action.pad);
      if (action.kind === 'command') void run(action.command);
    },
    /** Begins to follow the deck, until the function it gives back is called. */
    start: () => {
      const end = deck.follow(listeners);
      const stopTelling = $effect.root(() => {
        $effect(tellKeys);
        $effect(listing.hearing.tell);
        $effect(mixer.tell);
        $effect(grid.lendAgain);
        $effect(grid.dressAgain);
        $effect(() => {
          deck.knobsTurn(selected);
        });
        $effect(() => {
          deck.playsWhole(tape.isWhole);
        });
      });
      buttons.tellAgain();
      void midi.look();
      void sharing.look();
      void orSay("My samples can't be read", sampling.look);
      void orSay("My sounds can't be read", () => mine.look().then(callAfterMine));
      void deck.everything().then((all) => {
        take(all);
        if (all.problem) say(`No sound: ${all.problem}`);
        void showing.settle(switchesUsed);
      });
      const look = async () => {
        keyboards = await deck.keyboards();
      };
      void look();
      const timer = setInterval(() => void look(), LOOK_EVERY);
      return () => {
        clearInterval(timer);
        stopTelling();
        end();
      };
    },
  };
};

export type Session = ReturnType<typeof createSession>;
