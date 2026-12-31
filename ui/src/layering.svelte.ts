import { chosenAt, listSlider, type Slider, sliderOf } from './dials';
import { layerName } from './layers';
import type { Loop } from './length';
import { inRange } from './notes';
import { barsText, roundOf } from './song';
import { TURN } from './parts';
import type { Tape } from './tape.svelte';
import { createLayerTurns } from './layer-turns';
import type { Change } from './types/Change';
import type { Layer } from './types/Layer';
import type { Song } from './types/Song';
import type { When } from './types/When';

/** The beat, or a layer by its number in the list. */
export type Row = {
  readonly layer: number | null;
  readonly name: string;
  readonly muted: boolean;
  readonly volume: number;
  /** After how many bars it begins again, and whether that is with its part. The beat has one bar. */
  readonly bars: number;
  readonly isWhole: boolean;
  /** How long it can be. A slow move can be longer than its part. */
  readonly most: number;
  /** Whether it turns a knob, and has nothing that is loud or soft. */
  readonly isMove: boolean;
  /** In which bars it is heard while it is on. */
  readonly when: When;
  /** Whether it is so only here. */
  readonly different: boolean;
  /** Whether it has more than one sound that can get a layer of its own. */
  readonly splits: boolean;
};

/** As loud as it was made. It is the middle of the slider, so that it can be louder too. */
const AS_MADE = 1;
const LOUDEST = 2;
const LAYER_KNOB = 0;
export const LOUD_KNOB = 1;
const LENGTH_KNOB = 2;
const HEARD_KNOB = 3;
const OFF = 'Off';
/** What it says beside the name, and what the knob calls it. */
const HEARD: Readonly<Record<When, { readonly name: string; readonly about: string }>> = {
  always: { name: 'On', about: '' },
  lastBar: { name: 'Last bar only', about: 'last bar only' },
  notLastBar: { name: 'Not last bar', about: 'not in the last bar' },
};
const WHENS: readonly When[] = ['always', 'lastBar', 'notLastBar'];
const HEARD_CHOICES = [OFF, ...WHENS.map((when) => HEARD[when].name)];
const heardAt = ({ muted, when }: Row) => (muted ? 0 : WHENS.indexOf(when) + 1);
/** How far one press of − or + goes. */
const PRESS = 0.1;

export const volumeText = (volume: number) => String(Math.round(volume * 100));

const BEAT = {
  layer: null,
  name: 'Beat',
  bars: 1,
  isWhole: true,
  most: 1,
  isMove: false,
  splits: false,
} as const;
const rowOf = (one: Layer, layer: number, song: Song): Row => {
  const isMove = one.sweep !== null;
  const most = isMove ? song.longestMove : song.bars;
  const bars = roundOf(one, { bars: most });
  return {
    layer,
    name: `${String(layer + 1)} ${layerName(one)}`,
    muted: one.muted,
    volume: one.volume,
    when: one.when,
    bars,
    isWhole: bars === most,
    most,
    isMove,
    different: one.different,
    splits: one.splits,
  };
};
export const rowsOf = (song: Song): readonly Row[] => [
  { ...song.beat, ...BEAT, different: song.beatDifferent },
  ...song.layers.map((one, layer) => rowOf(one, layer, song)),
];

const roundText = ({ isMove, isWhole, bars, when }: Row) => {
  if (isMove) return barsText(bars);
  // What is only in one bar is not in every bar.
  return isWhole || when === 'lastBar' ? '' : `every ${bars === 1 ? 'bar' : barsText(bars)}`;
};

/** What is special about it, for beside its name. */
export const aboutRow = (row: Row) =>
  [roundText(row), HEARD[row.when].about, row.different ? 'different here' : '']
    .filter(Boolean)
    .join(', ');

/** A knob that comes past where it was made stops there. */
export const volumeAfter = (volume: number, by: number) => {
  const next = Math.round((volume + by) * 100) / 100;
  const isPast = (volume - AS_MADE) * (next - AS_MADE) < 0;
  return isPast ? AS_MADE : inRange(next, 0, LOUDEST);
};

export const loudnessSlider = ({ volume }: Row): Slider => ({
  ...sliderOf(
    { name: 'How loud', ends: ['Quiet', 'Loud'], choices: [] },
    LOUD_KNOB,
    volume / LOUDEST,
  ),
  text: volumeText(volume),
  most: LOUDEST * 100,
});

type Around = {
  readonly tape: Pick<Tape, 'song' | 'edit' | 'recording' | 'listening' | 'isBusy'>;
  readonly say: (message: string) => void;
};

/** How loud everything in the open part is, and whether it is heard. */
export const createLayering = ({ tape, say }: Around) => {
  let wanted = $state(0);
  let isPicked = $state(false);
  const { inTurn, whileThere } = createLayerTurns(() => tape.song);
  const rows = $derived(rowsOf(tape.song));
  const at = $derived(inRange(wanted, 0, rows.length - 1));
  const row = $derived(rows[at]);

  const choose = (next: number) => {
    wanted = inRange(next, 0, rows.length - 1);
    isPicked = false;
  };
  const pick = (next: number) => {
    choose(next);
    isPicked = true;
  };
  /** One after the other, so that quick turns all count, each for the layer that was chosen when it was made. */
  const change = (how: (row: Row) => Change | undefined) => {
    const mine = at;
    return whileThere(() => {
      const now = rows[mine];
      const next = now && how(now);
      return next && tape.edit(next);
    });
  };
  const setVolume = (next: (volume: number) => number) =>
    change(({ layer, volume, isMove }) => {
      const value = next(volume);
      return isMove || value === volume ? undefined : { kind: 'loudness', layer, volume: value };
    });
  /** Off, or on in some bars or in all. */
  const setHeard = (next: (choice: number) => number) =>
    change((row) => {
      const choice = inRange(next(heardAt(row)), 0, WHENS.length);
      if (choice === heardAt(row)) return undefined;
      const when = WHENS[choice - 1];
      return when
        ? { kind: 'when', layer: row.layer, when }
        : { kind: 'mute', layer: row.layer, muted: true };
    });

  /** The beat is one bar, and a part of one bar leaves nothing to choose. */
  const canBeShorter = $derived(row !== undefined && row.most > 1);
  const setBars = (next: (bars: number) => number) =>
    change(({ layer, bars, most }) => {
      const value = inRange(next(bars), 1, most);
      if (layer === null || value === bars) return undefined;
      return { kind: 'round', layer, bars: value === most ? null : value };
    });
  const loop = $derived.by((): Loop | undefined => {
    const layer = row?.layer ?? null;
    const own = layer === null ? undefined : tape.song.layers[layer];
    if (!canBeShorter || !row || row.isMove || layer === null || !own) return undefined;
    const { most } = row;
    return {
      // With a layer less, or in another part, that number can be another layer.
      key: [tape.song.open, tape.song.layers.length, layer].join(),
      bars: row.bars,
      most,
      layers: [{ ...own, bars: null }],
      change: (bars) => ({ kind: 'round', layer, bars: bars === most ? null : bars }),
      isBusy: tape.isBusy,
    };
  });
  const canSplit = $derived(row?.splits === true && !tape.recording && !tape.listening);
  const longer = (next: (bars: number) => number) => {
    if (canBeShorter && !tape.isBusy()) void setBars(next);
  };

  const dials = $derived.by((): readonly Slider[] => {
    if (!row) return [];
    return [
      {
        ...listSlider(
          { name: 'Layer', knob: LAYER_KNOB },
          rows.map(({ name }) => name),
          at,
        ),
        // The whole name is in the list, and too long beside the other knobs.
        text: row.layer === null ? row.name : String(row.layer + 1),
      },
      ...(row.isMove ? [] : [loudnessSlider(row)]),
      ...(canBeShorter
        ? [
            listSlider(
              { name: 'Length', knob: LENGTH_KNOB },
              Array.from({ length: row.most }, (_, at) => barsText(at + 1)),
              row.bars - 1,
            ),
          ]
        : []),
      listSlider({ name: 'Heard', knob: HEARD_KNOB }, HEARD_CHOICES, heardAt(row)),
    ];
  });

  return {
    get rows() {
      return rows;
    },
    get at() {
      return at;
    },
    get row() {
      return row;
    },
    choose,
    pick,
    /** Whether somebody picked this row here. The beat is also chosen before anybody did. */
    get isPicked() {
      return isPicked;
    },
    toggle: (which: number) => {
      choose(which);
      return change(({ layer, muted }) => ({ kind: 'mute', layer, muted: !muted }));
    },
    /** The chosen layer as something with a length of its own, if it can have one. */
    get loop() {
      return loop;
    },
    /** Whether the chosen one can be shorter than it is at most. */
    get canBeShorter() {
      return canBeShorter;
    },
    longerBy: (by: number) => {
      longer((bars) => bars + by);
    },
    louder: (presses: number) => setVolume((volume) => volumeAfter(volume, presses * PRESS)),
    /** Does the same with this layer in all other parts. */
    everywhere: async () => {
      const name = row?.layer === null ? 'Every beat' : 'This layer';
      const isDone = await change(({ layer }) => ({ kind: 'levelEverywhere', layer }));
      if (isDone) say(`${name} is as loud in all parts`);
    },
    remove: () => {
      if (tape.isBusy()) return undefined;
      return change(({ layer }): Change | undefined => {
        if (layer === null) return undefined;
        say('Taken out. Undo brings it back');
        return { kind: 'removeLayer', layer };
      });
    },
    /** Whether every sound in it can get a layer of its own now. */
    get canSplit() {
      return canSplit;
    },
    split: () =>
      inTurn(async () => {
        const layer = row?.layer ?? null;
        if (!canSplit || layer === null) return;
        const before = rows.length;
        if (!(await tape.edit({ kind: 'split', layer }))) return;
        say(`It is ${String(rows.length - before + 1)} layers now. Undo makes it one again`);
      }),
    get dials() {
      return dials;
    },
    turnBy: (knob: number, clicks: number) => {
      if (knob === LAYER_KNOB) pick(at + clicks);
      if (knob === LOUD_KNOB)
        void setVolume((volume) => volumeAfter(volume, clicks * TURN * LOUDEST));
      if (knob === LENGTH_KNOB) longer((bars) => bars + clicks);
      if (knob === HEARD_KNOB) void setHeard((choice) => choice + clicks);
    },
    turnTo: (knob: number, value: number) => {
      const slider = dials.find((one) => one.knob === knob);
      if (!slider) return;
      const choice = chosenAt(slider.choices, value);
      if (knob === LAYER_KNOB) pick(choice);
      if (knob === LOUD_KNOB)
        void setVolume((volume) => volumeAfter(volume, value * LOUDEST - volume));
      if (knob === LENGTH_KNOB) longer(() => choice + 1);
      if (knob === HEARD_KNOB) void setHeard(() => choice);
    },
  };
};

export type Layering = ReturnType<typeof createLayering>;
