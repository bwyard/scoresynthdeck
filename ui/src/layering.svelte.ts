import { chosenAt, listSlider, type Slider } from './dials';
import type { Loop } from './length';
import { inRange } from './notes';
import { barsText } from './song';
import { TURN } from './parts';
import type { Tape } from './tape.svelte';
import { createLayerTurns } from './layer-turns';
import type { Change } from './types/Change';
import {
  HEARD_CHOICES,
  heardAt,
  LOUD_KNOB,
  LOUDEST,
  loudnessSlider,
  type LayerRow,
  rowsOf,
  volumeAfter,
  WHENS,
} from './layering';

const LAYER_KNOB = 0;
const LENGTH_KNOB = 2;
const HEARD_KNOB = 3;
/** How far one press of − or + goes. */
const PRESS = 0.1;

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
  const change = (how: (row: LayerRow) => Change | undefined) => {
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
      pick(which);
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
