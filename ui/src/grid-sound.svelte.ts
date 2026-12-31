import type { Slider } from './dials';
import { isEmptyLayer } from './grid';
import type { GridRows } from './grid-rows.svelte';
import type { LayerTurns } from './layer-turns';
import { type Layering, LOUD_KNOB, loudnessSlider } from './layering.svelte';
import { layerName } from './layers';
import { isSameVoice } from './mine';
import { inRange } from './notes';
import { PIANO, setKnob, TURN, VOLUME_KNOB } from './parts';
import type { Tape } from './tape.svelte';
import type { DeckEvent } from './types/DeckEvent';
import type { Part } from './types/Part';

type Around = {
  readonly tape: Tape;
  readonly layering: Layering;
  readonly rows: GridRows;
  readonly turns: LayerTurns;
  readonly parts: () => readonly Part[];
  readonly slidersOf: (part: Part | undefined) => readonly Slider[];
  readonly play: (event: DeckEvent) => void;
  readonly say: (message: string) => void;
};
type Picking = {
  readonly open: number;
  readonly count: number;
  readonly layer: number;
  readonly old: Part | undefined;
};
type Next = (now: number) => number;

export const createGridSound = (around: Around) => {
  const { tape, layering, rows, turns, parts, slidersOf, play, say } = around;
  let picking = $state.raw<Picking | undefined>();

  const level = $derived(rows.layer === undefined ? undefined : layering.rows[rows.layer + 1]);
  const voice = $derived(rows.layer === undefined ? undefined : rows.voiceOf(rows.layer));
  const hasSound = $derived(rows.layer === undefined || voice !== undefined);
  const dials = $derived.by((): readonly Slider[] => {
    if (!level) return slidersOf(parts()[rows.part]);
    const own = voice ? slidersOf(voice).filter(({ knob }) => knob !== VOLUME_KNOB) : [];
    return level.isMove ? own : [...own, { ...loudnessSlider(level), knob: VOLUME_KNOB }];
  });

  const turnLayer = (layer: number, knob: number, next: Next) =>
    turns.whileThere(async () => {
      const old = tape.song.layers[layer]?.voice;
      const now = old?.knobs[knob];
      if (!old || now === undefined) return;
      const turned = { ...old, knobs: old.knobs.with(knob, inRange(next(now))) };
      await tape.edit({ kind: 'voice', layer, voice: turned, knob });
    });
  const turnPart = (knob: number, next: Next) => {
    const settings = parts()[rows.part];
    if (!settings) return;
    const now = knob === VOLUME_KNOB ? settings.volume : (settings.knobs[knob] ?? 0);
    play(setKnob(rows.part, knob, inRange(next(now))));
  };
  const turn = (knob: number, next: Next) => {
    if (!hasSound) return;
    if (rows.layer !== undefined && tape.song.layers[rows.layer]?.voice)
      void turnLayer(rows.layer, knob, next);
    else turnPart(knob, next);
  };
  const turnedLayer = $derived.by(() => {
    const own = tape.song.layers[rows.layer ?? -1];
    return own && (own.voice || !isEmptyLayer(own)) ? rows.layer : undefined;
  });
  const isLoudness = (knob: number) => level !== undefined && knob === VOLUME_KNOB;
  const chooseLevel = () => {
    if (rows.layer !== undefined) layering.choose(rows.layer + 1);
  };

  // Undo on Sounds can bring a layer back, and then the number is of another one.
  const isStill = ({ open, count }: Picking) =>
    tape.song.open === open && tape.song.layers.length === count;
  const give = async (layer: number, to: Part) => {
    const old = tape.song.layers[layer];
    if (!old?.voice || isSameVoice(old.voice, to)) return;
    const name = layerName(old);
    const hasMove = tape.song.layers.some(({ sweep }) => sweep?.sound === name);
    if (!(await tape.edit({ kind: 'voice', layer, voice: to, knob: null }))) return;
    if (hasMove) say(`The slow move of ${name} has stopped. Undo brings it back`);
  };
  const giveRow = (to: Part | undefined) => {
    if (!picking || !to || !isStill(picking)) return;
    const { layer } = picking;
    void turns.whileThere(() => give(layer, to));
  };

  return {
    get hasSound() {
      return hasSound;
    },
    get voice() {
      return voice;
    },
    get dials() {
      return dials;
    },
    get turnedLayer() {
      return turnedLayer;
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
    pickFor: (layer: number | undefined) => {
      const { open, layers } = tape.song;
      picking =
        layer === undefined
          ? undefined
          : { open, count: layers.length, layer, old: layers[layer]?.voice };
    },
    get pickingFor() {
      if (!picking || !isStill(picking)) return undefined;
      const { layer } = picking;
      return rows.lines.find(({ of }) => of.kind === 'layer' && of.layer === layer)?.name;
    },
    picked: () => {
      giveRow(parts()[PIANO]);
    },
    goBack: () => {
      giveRow(picking?.old);
    },
  };
};
