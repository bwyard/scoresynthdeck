import { tick } from 'svelte';
import { type Listed, listKnobs } from './dials';
import { EFFECT_DIALS } from './effects';
import type { Layering } from './layering.svelte';
import { inRange } from './notes';
import { SHAPE_DIALS, shapeName } from './shape';
import { barsText, TICKS_IN_BAR } from './song';
import { straightMove } from './slope';
import { isSameDial } from './sweep';
import type { Tape } from './tape.svelte';
import type { Layer } from './types/Layer';
import type { SlowKnob } from './types/SlowKnob';
import type { Sweep } from './types/Sweep';
import type { SweepDial } from './types/SweepDial';

type Knob = { readonly name: string; readonly dial: SweepDial };

/** From closed to open is what most songs need before a drop. */
const FIRST = shapeName('cutoff');
const PERCENTS = Array.from({ length: 21 }, (_, at) => at * 5);
const FROM = 20;
const TO = 100;
const SIZES: readonly number[] = [1, 2, 4, 8, 16, 32, 64, 128];

/** How many bars a move can take. The last one is as long as the part plays in a row. */
export const sizesUpTo = (longest: number) => [...SIZES.filter((bars) => bars < longest), longest];

const SHAPES: readonly Knob[] = SHAPE_DIALS.map(({ dial, name }) => ({
  name,
  dial: { kind: 'shape', dial },
}));
const EFFECTS: readonly Knob[] = EFFECT_DIALS.map(({ dial, name }) => ({
  name,
  dial: { kind: 'effect', dial },
}));
/** The knobs that the song can turn: those of a sound when there is one, and those of the whole song. */
const knobsFor = (hasSound: boolean, own: readonly SlowKnob[]): readonly Knob[] => [
  ...(hasSound ? SHAPES : []),
  ...own.map(({ knob, name }): Knob => ({ name, dial: { kind: 'knob', knob } })),
  ...EFFECTS,
];

/** The layer of the move that was just made. The same move again changes nothing, so then its knob and sound tell. */
const madeAt = (
  before: readonly Layer[],
  after: readonly Layer[],
  isIt: (one: Sweep) => boolean,
) => {
  const isMove = ({ sweep }: Layer) => sweep !== null && isIt(sweep);
  const isNew = (one: Layer, at: number) =>
    isMove(one) && JSON.stringify(one) !== JSON.stringify(before[at]);
  const changed = after.findLastIndex(isNew);
  return changed >= 0 ? changed : after.findLastIndex(isMove);
};

type Around = {
  readonly tape: Pick<Tape, 'song' | 'edit' | 'recording' | 'listening'>;
  readonly layering: Pick<Layering, 'row' | 'choose'>;
  readonly say: (message: string) => void;
  /** Goes back to the layers, where the new move is. */
  readonly leave: () => void;
};

/** Lets the song turn a knob from here to there, without anybody who plays. */
export const createSweeping = ({ tape, layering, say, leave }: Around) => {
  let wantedKnob = $state(FIRST);
  let from = $state(FROM);
  let to = $state(TO);
  /** As long as it can be, until somebody chooses. */
  let wantedBars = $state<number | null>(null);

  const layer = $derived(layering.row?.layer ?? null);
  const chosen = $derived(layer === null ? undefined : tape.song.layers[layer]);
  const knobs = $derived(knobsFor(!chosen || chosen.notes.length > 0, chosen?.knobs ?? []));
  const at = $derived(
    Math.max(
      knobs.findIndex(({ name }) => name === wantedKnob),
      0,
    ),
  );
  const knob = $derived(knobs[at]);
  const longest = $derived(tape.song.longestMove);
  const sizes = $derived(sizesUpTo(longest));
  const over = $derived(Math.min(wantedBars ?? longest, longest));
  const sizeAt = $derived(sizes.findLastIndex((bars) => bars <= over));

  const percent = (name: string, now: number, set: (next: number) => void): Listed => ({
    name,
    choices: PERCENTS.map(String),
    at: PERCENTS.indexOf(now),
    choose: (next) => {
      set(PERCENTS[next] ?? now);
    },
  });
  const lists = $derived.by((): readonly Listed[] => [
    {
      name: 'What moves',
      choices: knobs.map(({ name }) => name),
      at,
      choose: (next) => {
        wantedKnob = knobs[next]?.name ?? FIRST;
      },
    },
    percent('From', from, (next) => {
      from = next;
    }),
    percent('To', to, (next) => {
      to = next;
    }),
    {
      name: 'Over',
      choices: sizes.map(barsText),
      at: sizeAt,
      choose: (next) => {
        wantedBars = sizes[next] ?? null;
      },
    },
  ]);
  const turning = listKnobs(() => lists);

  const whose = $derived.by(() => {
    if (knob?.dial.kind === 'effect') return 'everything you hear';
    return chosen ? `${chosen.sounds.join(' and ')} everywhere in this part` : 'the whole beat';
  });
  const about = $derived.by(() => {
    const [name, waits] = [knob?.name ?? '', longest - over];
    const way = `to ${String(to)} in ${barsText(over)}, for ${whose}.`;
    return waits > 0
      ? `${name} stays at ${String(from)} for ${barsText(waits)}, and then goes ${way}`
      : `${name} goes from ${String(from)} ${way}`;
  });

  const make = async () => {
    if (!knob) return;
    if (tape.recording || tape.listening) {
      say('Finish the recording first');
      return;
    }
    const { dial } = knob;
    const ends = { from: from / 100, to: to / 100 };
    const before = tape.song.layers;
    const sounds = chosen?.sounds ?? ['Beat'];
    if (!(await tape.edit({ kind: 'sweep', layer, dial, ...ends, bars: over }))) return;
    const isIt = (one: Sweep) =>
      isSameDial(one.dial, dial) && (one.sound === null || sounds.includes(one.sound));
    layering.choose(madeAt(before, tape.song.layers, isIt) + 1);
    leave();
    // Only what is said after a page opened is news there.
    await tick();
    say('Press Play to hear it. Undo takes it away');
  };

  return {
    get dials() {
      return turning.dials;
    },
    turnBy: turning.turnBy,
    turnTo: turning.turnTo,
    /** What can be chosen, in the order of the knobs. */
    get lists() {
      return lists;
    },
    /** One further or one back in a list. */
    step: (list: Listed, by: number) =>
      list.choose(inRange(list.at + by, 0, list.choices.length - 1)),
    /** The line it will make. */
    get slope() {
      const points = straightMove({ from: from / 100, to: to / 100, over }, longest);
      return { points, ticks: longest * TICKS_IN_BAR };
    },
    get about() {
      return about;
    },
    get longer() {
      return tape.song.order.length > 0
        ? 'For a longer one, press More often on Build first.'
        : 'For a longer one, give the loop more bars, or copy it on Build first.';
    },
    make,
  };
};
