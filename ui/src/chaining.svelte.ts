import { boxName, type Effect, effectsOf } from './boxes';
import type { Slider } from './dials';
import { layerName } from './layers';
import type { List } from './more.svelte';
import { inRange } from './notes';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { Part } from './types/Part';
import type { Rack } from './types/Rack';
import type { RigChange } from './types/RigChange';
import type { Sent } from './types/Sent';
import type { Through } from './types/Through';

/** How many knobs are under the screen, beside the one for the volume. */
const BANK = 4;
/** An echo that keeps time with the song again begins at three quarters of a beat. */
const FIRST_BEATS = 3;
export const NO_RACK: Rack = { ready: [], boxes: [], beats: [], most: 0 };

const keyOf = (sent: Sent) => JSON.stringify(sent);

type Given = {
  readonly tape: Pick<Tape, 'song' | 'edit'>;
  readonly rack: () => Rack;
  readonly parts: () => readonly Part[];
  readonly selected: () => number;
  readonly name: (part: number) => string;
  readonly say: (message: string) => void;
};

/** The effects that a sound, a layer or the whole song goes through, one after another. */
export const createChaining = ({ tape, rack, parts, selected, name, say }: Given) => {
  const inTurn = createTurns();
  /** A layer or the whole song. Without it, the page is for the chosen pad or the piano. */
  let fixed = $state.raw<Sent | null>(null);
  /** The last one can be chosen before the deck has told its number. */
  let chosenId = $state<number | null | 'last'>(null);
  /** Which sound that is the last one of. */
  let lastOf = $state('');
  let bank = $state(0);
  let listed = $state<'ready' | 'more'>('ready');

  const what = $derived.by((): Sent => {
    const isGone = fixed?.kind === 'layer' && !tape.song.layers[fixed.layer];
    return fixed && !isGone ? fixed : { kind: 'part', part: selected() };
  });
  const wayOf = (sent: Sent): Through | undefined => {
    if (sent.kind === 'part') return parts()[sent.part]?.strip?.through;
    if (sent.kind === 'layer') return tape.song.layers[sent.layer]?.strip.through;
    return tape.song.mixer.through;
  };
  const rig = $derived(tape.song.rigs[(wayOf(what)?.rig ?? 0) - 1]);
  const effects = $derived(effectsOf(rack(), rig));
  const chosen = $derived(
    chosenId === 'last' && lastOf === keyOf(what)
      ? effects.at(-1)
      : (effects.find(({ id }) => id === chosenId) ?? effects[0]),
  );
  const place = $derived(chosen ? effects.indexOf(chosen) : -1);
  const banks = $derived(Math.ceil((chosen?.knobs.length ?? 0) / BANK));
  const from = $derived(Math.min(bank, Math.max(banks - 1, 0)) * BANK);
  const soundName = $derived.by(() => {
    if (what.kind === 'part') return name(what.part);
    const layer = what.kind === 'layer' ? tape.song.layers[what.layer] : undefined;
    return what.kind === 'layer' && layer
      ? `Layer ${String(what.layer + 1)}: ${layerName(layer)}`
      : 'Whole song';
  });

  const choose = (id: number | null | 'last') => {
    if (id !== chosen?.id) bank = 0;
    chosenId = id;
    lastOf = keyOf(what);
  };
  /** Whether the deck took it. When it refuses, it says why. */
  const change = (how: RigChange) => tape.edit({ kind: 'effects', what, how });
  const add = (at: number) =>
    inTurn(async () => {
      const kind = rack().boxes[at]?.kind;
      if (!kind || !(await change({ kind: 'put', kindOfBox: kind }))) return;
      choose('last');
      say(`${boxName(kind)} is at the end. Turn its knobs`);
    });
  const useReady = (at: number) =>
    inTurn(async () => {
      const ready = rack().ready[at];
      const had = effects.length > 0;
      if (!ready || !(await change({ kind: 'ready', ready: at }))) return;
      choose(null);
      say(had ? `${ready.name}. Undo brings the old effects back` : ready.name);
    });
  const lists: Readonly<Record<typeof listed, () => List>> = {
    ready: () => ({
      name: 'Ready-made effects',
      names: rack().ready.map(({ name }) => name),
      at: rack().ready.findIndex(({ name }) => name === rig?.ready),
      pick: (at) => {
        void useReady(at);
      },
    }),
    more: () => ({
      name: 'Add an effect',
      names: rack().boxes.map(({ kind }) => boxName(kind)),
      at: -1,
      pick: (at) => {
        void add(at);
      },
    }),
  };

  /** One after the other, so that quick turns all count. */
  const turn = (knob: number, to: (value: number, step: number) => number) => {
    const id = chosen?.id;
    return inTurn(async () => {
      const own = effects.find((one) => one.id === id)?.knobs[knob];
      if (!own) return;
      const { slider, step } = own;
      const value = inRange(to(slider.value, step));
      if (value !== slider.value) await change(own.to(value));
    });
  };
  /** Does it to the chosen effect. */
  const withChosen = (how: (effect: Effect) => RigChange) => () => {
    const id = chosen?.id;
    return inTurn(async () => {
      const effect = effects.find((one) => one.id === id);
      if (effect) await change(how(effect));
    });
  };
  const shift = (later: boolean) =>
    withChosen(({ id }) => {
      choose(id);
      return { kind: 'shift', id, later };
    });

  return {
    /** Opens it for the chosen pad or the piano, or for something that stays when another pad is hit. */
    begin: (sent: Sent | null) => {
      fixed = sent;
      bank = 0;
      chosenId = null;
    },
    get what() {
      return what;
    },
    get soundName() {
      return soundName;
    },
    get effects() {
      return effects;
    },
    get nothingText() {
      const layer = what.kind === 'layer' ? tape.song.layers[what.layer] : undefined;
      return layer?.effects === 'different'
        ? 'Its notes have different effects. One that you add here is for all of them instead.'
        : 'No effect yet. Add one, or pick a ready-made one.';
    },
    get chosen() {
      return chosen;
    },
    choose,
    /** How much of what the deck can do at once is used by all effects of the song. */
    get used() {
      return `${String(tape.song.points)} of ${String(rack().most)}`;
    },
    /** Which of the two lists the box over the page shows. */
    listReady: () => {
      listed = 'ready';
    },
    listMore: () => {
      listed = 'more';
    },
    isMore: false,
    showMore: () => undefined,
    get list() {
      return lists[listed]();
    },
    get canGoEarlier() {
      return place > 0;
    },
    get canGoLater() {
      return place >= 0 && place < effects.length - 1;
    },
    earlier: shift(false),
    later: shift(true),
    toggle: withChosen(({ id, isOff }) => ({ kind: 'off', id, off: !isOff })),
    toggleTime: withChosen(({ id, isInTime }) => ({
      kind: 'beats',
      id: id ?? 0,
      beats: isInTime ? null : FIRST_BEATS,
    })),
    pickChoice: (choice: number) =>
      withChosen(({ id }) => ({ kind: 'choice', id: id ?? 0, choice }))(),
    takeOut: () => {
      const { name = '' } = chosen ?? {};
      const beside = effects[place + 1] ?? effects[place - 1];
      const id = chosen?.id;
      return inTurn(async () => {
        if (id === undefined || !(await change({ kind: 'takeOut', id }))) return;
        choose(beside?.id ?? null);
        say(`${name} is out. Undo brings it back`);
      });
    },
    /** The knobs under the screen turn four at a time. */
    get bankText() {
      return banks > 1
        ? `Knobs ${String(from + 1)} to ${String(Math.min(from + BANK, chosen?.knobs.length ?? 0))}`
        : undefined;
    },
    nextBank: () => {
      bank = (from / BANK + 1) % banks;
    },
    /** Whether the knobs under the screen turn this one now. */
    isInHand: (knob: number) => knob >= from && knob < from + BANK,
    slide: (knob: number, value: number) => turn(knob, () => value),
    get dials(): readonly Slider[] {
      const now = chosen?.knobs.slice(from, from + BANK) ?? [];
      return now.map(({ slider }, knob) => ({ ...slider, knob }));
    },
    turnTo: (knob: number, value: number) => {
      void turn(from + knob, () => value);
    },
    turnBy: (knob: number, clicks: number) => {
      void turn(from + knob, (value, step) => value + clicks * step);
    },
  };
};
