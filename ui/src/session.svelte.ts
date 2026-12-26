import type { Deck, Listeners } from './deck';
import { createCoach } from './guiding.svelte';
import { createFingers } from './fingers';
import { allOf, nameOf, readyOf } from './ready';
import type { Group } from './types/Group';
import type { Preset } from './types/Preset';
import type { Command } from './commands';
import { createButtons, type Store } from './buttons.svelte';
import type { Action } from './keyboard';
import { createLights } from './lights.svelte';
import { inRange, movedBy } from './notes';
import { PIANO, setKnob, soundFurther, turned } from './parts';
import { type Arrow, isArrow } from './steer';
import { stepOf, TEMPO } from './song';
import { createTape } from './tape.svelte';
import type { Control } from './types/Control';
import type { DeckEvent } from './types/DeckEvent';
import type { Everything } from './types/Everything';
import type { Part } from './types/Part';
import type { Sound } from './types/Sound';

const MIDDLE_C = 60;
const POINTS = 512;
const PREVIEW = 500;
const LOOK_EVERY = 2000;

const FASTER = 5;

/** What takes the most room now. `pads` is where it begins. The PC window has no beat or settings. */
export type Side = 'pads' | 'beat' | 'sounds' | 'songs' | 'settings' | 'help';

/** Everything the window knows and can do. The deck is given, so that a test can use another one. */
export const createSession = (deck: Deck, store: Store) => {
  let sounds = $state.raw<readonly Sound[]>([]);
  let groups = $state.raw<readonly Group[]>([]);
  let parts = $state.raw<readonly Part[]>([]);
  let device = $state(false);
  let selected = $state(PIANO);
  let lowest = $state(48);
  /** What a step on the piano plays: the last key that was pressed. */
  let pianoNote = $state(MIDDLE_C);
  let side = $state<Side>('pads');
  let message = $state('Play something!');
  let keyboards = $state.raw<readonly string[]>([]);
  let wave = $state.raw<readonly number[]>(Array<number>(POINTS).fill(0));
  let steering: ((arrow: Arrow) => void) | undefined;
  let previewEnd: ReturnType<typeof setTimeout> | undefined;

  const part = $derived(parts[selected]);
  const sound = $derived(part && sounds[part.sound]);
  const ready = $derived(readyOf(groups, part));

  const say = (next: string) => {
    message = next;
  };
  const tape = createTape(deck, say);
  const lights = createLights();
  const fingers = createFingers(deck.play);
  const buttons = createButtons(store);
  const coach = createCoach();

  const ownNote = () => (selected === PIANO ? pianoNote : (part?.note ?? MIDDLE_C));
  const hitPad = (by: string, pad: number) => {
    const note = parts[pad]?.note;
    if (note !== undefined) fingers.press(by, pad, note);
  };
  const hitKey = (by: string, note: number) => {
    fingers.press(by, PIANO, note);
  };

  const preview = () => {
    fingers.press('preview', selected, ownNote());
    clearTimeout(previewEnd);
    previewEnd = setTimeout(() => {
      fingers.letGo('preview');
    }, PREVIEW);
  };
  /** Changes the sound, and plays it once unless that would end up in the recording. */
  const choose = (next: number) => {
    fingers.letGo('preview');
    deck.play({ kind: 'sound', part: selected, sound: next });
    if (!tape.recording) preview();
  };
  const chooseReady = (next: Preset) => {
    fingers.letGo('preview');
    deck.play({ kind: 'sound', part: selected, sound: next.sound });
    next.knobs.forEach((value, knob) => {
      deck.play({ kind: 'knob', part: selected, knob, value });
    });
    if (!tape.recording) preview();
  };
  /** Goes through the ready-made sounds, or through the synths when somebody makes their own. */
  const pick = (by: number) => {
    const all = allOf(groups);
    const next = ready && all[soundFurther(all.indexOf(ready), by, all.length)];
    if (next) chooseReady(next);
    else if (part) choose(soundFurther(part.sound, by, sounds.length));
  };
  const moveKeys = (octaves: number) => {
    lowest = movedBy(lowest, octaves);
  };
  const show = async (next: Side) => {
    side = side === next ? 'pads' : next;
    if (side === 'songs') await tape.look();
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
  const take = (all: Everything) => {
    ({ sounds, groups, parts, device } = all);
    tape.show(all.song);
  };

  const commands: Readonly<Record<Command, () => unknown>> = {
    play: tape.togglePlay,
    record: tape.toggleRecord,
    microphone: tape.toggleMicrophone,
    click: tape.toggleClick,
    undo: tape.undo,
    sounds: () => show('sounds'),
    beat: () => show('beat'),
    songs: () => show('songs'),
    settings: () => show('settings'),
    help: () => show('help'),
    save,
    slower: () => speedUp(-FASTER),
    faster: () => speedUp(FASTER),
    back: () => {
      side = 'pads';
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
  };
  const pressButton = (button: string) => {
    if (isArrow(button)) steering?.(button);
    const job = buttons.jobOf(button);
    if (job) commands[job]();
  };

  const follow = (event: DeckEvent) => {
    lights.follow(event);
    if (event.kind !== 'noteOn') return;
    selected = event.part;
    if (event.part === PIANO) pianoNote = event.note;
  };
  const touched = (control: Control) => {
    if (control.kind === 'lowest') lowest = control.note;
    if (control.kind === 'press') pressButton(control.button);
    if (control.kind === 'turn' && part)
      deck.play(turned(selected, part, control.knob, control.by));
  };

  const listeners: Listeners = {
    live: follow,
    parts: (next) => {
      parts = next;
    },
    song: tape.show,
    control: touched,
    loop: ([to, note]) => {
      lights.flash(to, note);
    },
    step: tape.moveTo,
    microphone: tape.heard,
    drawing: (more) => {
      wave = [...wave, ...more].slice(-POINTS);
    },
  };

  return {
    tape,
    lights,
    fingers,
    buttons,
    coach,
    commands,
    pressButton,
    get sounds() {
      return sounds;
    },
    get groups() {
      return groups;
    },
    /** The ready-made sound that is playing now, if it is one. */
    get ready() {
      return ready;
    },
    nameOf: (of: Part | undefined) => nameOf(groups, sounds, of),
    get parts() {
      return parts;
    },
    get part() {
      return part;
    },
    get sound() {
      return sound;
    },
    get device() {
      return device;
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
    get message() {
      return message;
    },
    get keyboards() {
      return keyboards;
    },
    get wave() {
      return wave;
    },
    /** Sends the arrows to a screen, until the function it gives back is called. */
    steerWith: (screen: (arrow: Arrow) => void) => {
      steering = screen;
      return () => {
        steering = undefined;
      };
    },
    hitPad,
    hitKey,
    /** Moves a finger that already plays the piano to another key. */
    slide: (by: string, note: number) => {
      if (fingers.partOf(by) === PIANO) hitKey(by, note);
    },
    choose,
    chooseReady,
    show,
    turnTo: (knob: number, value: number) => {
      deck.play(setKnob(selected, knob, value));
    },
    toggleStep: (step: number) => {
      const isFilled = stepOf(tape.song, selected, step) !== null;
      return tape.edit({ kind: 'step', part: selected, step, note: isFilled ? null : ownNote() });
    },
    open: async (name: string) => {
      const all = await tape.open(name);
      if (!all) return;
      take(all);
      side = 'pads';
    },
    act: (by: string, action: Action) => {
      if (action.kind === 'key') hitKey(by, lowest + action.above);
      if (action.kind === 'pad') hitPad(by, action.pad);
      if (action.kind === 'command') commands[action.command]();
    },
    /** Begins to follow the deck, until the function it gives back is called. */
    start: () => {
      const end = deck.follow(listeners);
      void deck.everything().then((all) => {
        take(all);
        if (all.problem) say(`No sound: ${all.problem}`);
      });
      const look = async () => {
        keyboards = await deck.keyboards();
      };
      void look();
      const timer = setInterval(() => void look(), LOOK_EVERY);
      return () => {
        clearInterval(timer);
        end();
      };
    },
  };
};

export type Session = ReturnType<typeof createSession>;
