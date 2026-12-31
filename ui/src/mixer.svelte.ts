import type { Deck } from './deck';
import { type Slider, sliderOf } from './dials';
import { layerName } from './layers';
import { volumeAfter } from './layering.svelte';
import { inRange } from './notes';
import { PIANO, TURN, VOLUME_KNOB } from './parts';
import {
  type Dial,
  DIALS,
  heardAt,
  isPartOff,
  isSameLine,
  placeFor,
  putAt,
  stripOf,
  textOf,
  turnedTo,
  WHOLE,
  type Which,
} from './strip';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { Change } from './types/Change';
import type { Layer } from './types/Layer';
import type { Part } from './types/Part';
import type { Solo } from './types/Solo';
import type { Speakers } from './types/Speakers';

/** The mixer has a volume from 0 to 1 for everything. A layer can be twice as loud as it was made. */
const LAYER_MOST = 2;
const PERCENT = 100;
const PADS = 16;
const [VOLUME] = DIALS;

type Line = {
  readonly which: Which;
  readonly name: string;
  readonly isOff: boolean;
  readonly values: Readonly<Record<Dial, number>>;
};

type Given = {
  readonly deck: Pick<Deck, 'play' | 'solo'>;
  readonly tape: Pick<Tape, 'song' | 'edit'>;
  readonly parts: () => readonly Part[];
  readonly selected: () => number;
  /** Chooses a part without letting it be heard. */
  readonly select: (part: number) => void;
  readonly name: (part: number) => string;
  readonly say: (message: string) => void;
};

const dialNamed = (dial: Dial) => DIALS.find((one) => one.dial === dial) ?? DIALS[0];

/** Every sound with its sliders, and what is done to the whole song. */
export const createMixer = ({ deck, tape, parts, selected, select, name, say }: Given) => {
  const inTurn = createTurns();
  let shown = $state<Dial>('volume');
  let isWhole = $state(false);
  /** The layer that the knobs are for. Without one they are for the chosen part, also when a pad is hit. */
  let layer = $state<number | null>(null);
  /** What alone is heard, and the layers there were then. A number says nothing once those are others. */
  let alone = $state.raw<{ readonly solo: Solo; readonly at: string } | null>(null);
  let told: Solo | null = null;

  const { song } = $derived({ song: tape.song });
  const here = $derived(`${String(song.open)} ${String(song.layers.length)}`);
  const solo = $derived(
    alone && (alone.solo.kind === 'part' || alone.at === here) ? alone.solo : null,
  );
  const sideOf = (part: number) => (part === PIANO ? song.mix.keys : song.mix.beat).speakers;
  const heard = (of: Part | Layer, speakers: Speakers) => {
    const strip = stripOf(of);
    return { ...strip, place: heardAt(strip.place, speakers) };
  };
  const lines = $derived<readonly Line[]>([
    ...parts().map((part, at) => ({
      which: { kind: 'part', part: at } as const,
      name: at === PIANO ? `Piano keys: ${name(at)}` : `${String(at)} ${name(at)}`,
      isOff: isPartOff(song.mixer, at),
      values: { ...heard(part, sideOf(at)), volume: part.volume },
    })),
    // A slow move has no sound of its own.
    ...song.layers.flatMap((one, at) =>
      one.sweep
        ? []
        : [
            {
              which: { kind: 'layer', layer: at } as const,
              name: `Layer ${String(at + 1)}: ${layerName(one)}`,
              isOff: one.muted,
              values: { ...heard(one, one.output.speakers), volume: one.volume / LAYER_MOST },
            },
          ],
    ),
  ]);
  const chosen = $derived<Which>(
    layer !== null && song.layers[layer]?.sweep === null
      ? { kind: 'layer', layer }
      : { kind: 'part', part: selected() },
  );
  const line = $derived(lines.find(({ which }) => isSameLine(which, chosen)));

  const choose = (which: Which) => {
    layer = which.kind === 'layer' ? which.layer : null;
    if (which.kind === 'part') select(which.part);
  };
  const changeOf = (at: number, dial: Dial, value: number): Change =>
    dial === 'volume'
      ? { kind: 'loudness', layer: at, volume: value * LAYER_MOST }
      : { kind: 'strip', layer: at, dial, value };
  /** One after the other, so that quick turns all count. */
  const set = ({ which }: Pick<Line, 'which'>, dial: Dial, to: (value: number) => number) =>
    inTurn(async () => {
      const now = lines.find((one) => isSameLine(one.which, which));
      if (!now) return;
      const value = inRange(to(now.values[dial]));
      if (value === now.values[dial]) return;
      if (which.kind === 'layer') {
        await tape.edit(changeOf(which.layer, dial, value));
        return;
      }
      const { part } = which;
      const sent = dial === 'place' ? placeFor(value, sideOf(part)) : value;
      deck.play(
        dial === 'volume'
          ? { kind: 'volume', part, value }
          : { kind: 'strip', part, dial, value: sent },
      );
    });
  const wordsFor = ({ which }: Pick<Line, 'which'>, dial: Dial, value: number) =>
    which.kind === 'layer' && dial === 'volume'
      ? String(Math.round(value * LAYER_MOST * PERCENT))
      : textOf(dialNamed(dial) ?? { dial, name: '', ends: ['', ''] }, value);

  const sliderFor = (dial: Dial, knob: number): Slider[] => {
    const named = dialNamed(dial);
    if (!line || !named) return [];
    const { name, ends } = named;
    const value = line.values[dial];
    return [
      {
        ...sliderOf({ name, ends, choices: [] }, knob, value),
        text: wordsFor(line, dial, value),
        ...(line.which.kind === 'layer' && dial === 'volume' && { most: LAYER_MOST * PERCENT }),
      },
    ];
  };
  const wholeSliders = $derived(
    WHOLE.map((named, knob): Slider => {
      const { dial, name, ends } = named;
      const value = song.mixer[dial];
      const slider = sliderOf({ name, ends, choices: [] }, knob, value);
      return { ...slider, text: textOf(named, value) };
    }),
  );
  const dials = $derived([
    ...(isWhole ? wholeSliders : DIALS.flatMap(({ dial }, knob) => sliderFor(dial, knob))),
    ...sliderFor('volume', VOLUME_KNOB),
  ]);
  const dialAt = (knob: number) => (knob === VOLUME_KNOB ? VOLUME : DIALS[knob]);
  const isForWhole = (knob: number) => isWhole && knob !== VOLUME_KNOB;

  const setWhole = (knob: number, to: (value: number) => number) =>
    inTurn(() => {
      const dial = WHOLE[knob]?.dial;
      if (!dial) return undefined;
      const value = inRange(to(tape.song.mixer[dial]));
      return value === tape.song.mixer[dial]
        ? undefined
        : tape.edit({ kind: 'mixer', dial, value });
    });
  /** What a click of a knob makes of a value. */
  const turned = (which: Which, dial: Dial, clicks: number) => (value: number) => {
    if (which.kind === 'layer' && dial === 'volume')
      return volumeAfter(value * LAYER_MOST, clicks * TURN * LAYER_MOST) / LAYER_MOST;
    const named = dialNamed(dial);
    return named ? turnedTo(named, value, clicks * TURN) : value;
  };

  return {
    /** Every line, with what its slider shows. */
    get lines() {
      return lines.map((one) => ({
        ...one,
        value: one.values[shown],
        text: wordsFor(one, shown, one.values[shown]),
        isChosen: isSameLine(one.which, chosen),
        isAlone: isSameLine(one.which, solo),
      }));
    },
    get shown() {
      return shown;
    },
    show: (next: Dial) => {
      shown = next;
    },
    get isWhole() {
      return isWhole;
    },
    toggleWhole: () => {
      isWhole = !isWhole;
    },
    choose,
    slide: (one: Pick<Line, 'which'>, value: number) => {
      choose(one.which);
      return set(one, shown, () => value);
    },
    toggle: ({ which, isOff }: Pick<Line, 'which' | 'isOff'>) => {
      choose(which);
      return tape.edit(
        which.kind === 'layer'
          ? { kind: 'mute', layer: which.layer, muted: !isOff }
          : { kind: 'off', part: which.part, off: !isOff },
      );
    },
    /** Lets only this one be heard, beside what is played by hand. It is never saved. */
    toggleSolo: ({ which, name }: Pick<Line, 'which' | 'name'>) => {
      choose(which);
      const isAlone = isSameLine(which, solo);
      alone = isAlone ? null : { solo: which, at: here };
      say(isAlone ? 'Everything is heard again' : `Only this is heard: ${name}`);
    },
    /** Tells the deck, when it is something else than the last time. */
    tell: () => {
      if (isSameLine(told, solo)) return;
      told = solo;
      deck.solo(solo);
    },
    leave: () => {
      alone = null;
    },
    /** Whether the chosen layer can be made the same in other parts. */
    get canBeEverywhere() {
      return chosen.kind === 'layer' && song.order.length > 0;
    },
    everywhere: async () => {
      if (chosen.kind !== 'layer') return;
      if (!(await tape.edit({ kind: 'stripEverywhere', layer: chosen.layer }))) return;
      say('This layer is the same in all parts');
    },
    /** What is done to the whole song. */
    get whole() {
      return wholeSliders;
    },
    slideWhole: (knob: number, value: number) => setWhole(knob, () => value),
    get room() {
      const { mixer, kick } = song;
      return { isOn: mixer.isMakingRoom, kick: `${String(kick)} ${name(kick)}` };
    },
    toggleRoom: () => tape.edit({ kind: 'makeRoom', on: !song.mixer.isMakingRoom }),
    kickBy: (by: number) =>
      inTurn(() =>
        tape.edit({ kind: 'kick', part: ((tape.song.kick - 1 + by + PADS) % PADS) + 1 }),
      ),
    get dials() {
      return dials;
    },
    turnTo: (knob: number, value: number) => {
      if (isForWhole(knob)) {
        void setWhole(knob, () => value);
        return;
      }
      const named = dialAt(knob);
      if (named && line) void set(line, named.dial, () => putAt(named, value));
    },
    turnBy: (knob: number, clicks: number) => {
      if (isForWhole(knob)) {
        const named = WHOLE[knob];
        if (named) void setWhole(knob, (value) => turnedTo(named, value, clicks * TURN));
        return;
      }
      const dial = dialAt(knob)?.dial;
      if (dial && line) void set(line, dial, turned(line.which, dial, clicks));
    },
  };
};
