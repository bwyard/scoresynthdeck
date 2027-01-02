import { type Slider, sliderOf } from './dials';
import { timeSlider } from './effects';
import { inRange } from './notes';
import { TURN } from './parts';
import { capital } from './paths';
import type { BoxDial } from './types/BoxDial';
import type { BoxKind } from './types/BoxKind';
import type { Rack } from './types/Rack';
import type { Rig } from './types/Rig';
import type { RigBox } from './types/RigBox';
import type { RigChange } from './types/RigChange';

export const BOX_NAMES: Readonly<Record<BoxKind, string>> = {
  echo: 'Delay',
  reverb: 'Reverb',
  svf: 'Filter',
  distortion: 'Distortion',
  chorus: 'Chorus',
  flanger: 'Flanger',
  phaser: 'Phaser',
  rotary: 'Rotary speaker',
  grains: 'Grains',
  resonator: 'Resonator',
  level: 'Volume and place',
};
export const boxName = (kind: BoxKind) => BOX_NAMES[kind];

/** What a setting is called where its own name says too little. */
const DIAL_NAMES: Readonly<Record<string, string>> = {
  ring: 'Resonance',
  wait: 'Pre-delay',
  level: 'Volume',
};
const dialName = (kind: BoxKind, { name }: BoxDial) =>
  kind === 'svf' && name === 'pitch' ? 'Cutoff' : (DIAL_NAMES[name] ?? capital(name));

const percent = (value: number) => String(Math.round(value * 100));
const whole = (value: number) => String(Math.round(value));
const seconds = (value: number) =>
  value < 1 ? `${whole(value * 1000)} ms` : `${value.toFixed(1)} s`;
const hertz = (value: number) =>
  value < 1000 ? `${whole(value)} Hz` : `${(value / 1000).toFixed(1)} kHz`;
const notes = (value: number) => `${value > 0 ? '+' : ''}${whole(value)}`;
const side = (value: number) => {
  const away = Math.round(value * 100);
  if (away === 0) return 'Middle';
  return `${away < 0 ? 'Left' : 'Right'} ${String(Math.abs(away))}`;
};
/** How the value of a setting is written, when it is not a share of all there is. */
const TEXTS: Readonly<Record<string, (value: number) => string>> = {
  time: seconds,
  length: seconds,
  wait: seconds,
  rate: (value) => `${value.toFixed(value < 1 ? 2 : 1)} Hz`,
  density: (value) => `${value.toFixed(1)} /s`,
  ring: (value) => value.toFixed(1),
  boost: (value) => `${whole(value)} dB`,
  voices: whole,
  stages: whole,
  place: side,
};
const textOf = ({ name, isInOctaves }: BoxDial, value: number) => {
  if (name === 'pitch') return isInOctaves ? hertz(value) : notes(value);
  // The room of a reverb has a share, and a grain has a length.
  if (name === 'size' && isInOctaves) return seconds(value);
  return (TEXTS[name] ?? percent)(value);
};

/** Where a value is on its way from the least to the most, from 0 to 1. */
export const placeOf = ({ least, most, isInOctaves }: BoxDial, value: number) =>
  inRange(
    isInOctaves
      ? Math.log(value / least) / Math.log(most / least)
      : (value - least) / (most - least),
  );
export const valueAt = ({ least, most, isInOctaves }: BoxDial, place: number) =>
  isInOctaves ? least * (most / least) ** place : least + (most - least) * place;

/** A knob of an effect, and what it asks for when it is turned. */
export type EffectKnob = {
  readonly slider: Slider;
  readonly to: (value: number) => RigChange;
  /** How far one click goes. A list goes on by one. */
  readonly step: number;
};
const freeKnob = (name: string, knob: number, value: number): Slider =>
  sliderOf({ name, ends: ['', ''], choices: [] }, knob, value);

/** The time of an echo that keeps time with the song goes through the lengths of notes. */
const beatKnob = (
  { id }: RigBox,
  { name, knob }: Pick<Slider, 'name' | 'knob'>,
  at: number,
  count: number,
): EffectKnob => ({
  slider: timeSlider(name, knob, (at + 0.5) / count),
  to: (value) => ({ kind: 'beats', id, beats: Math.min(Math.floor(value * count), count - 1) }),
  step: 1 / count,
});

const knobsOfBox = ({ boxes, beats }: Rack, box: RigBox): readonly EffectKnob[] => {
  const { id, kind } = box;
  const dials = boxes.find((spec) => spec.kind === kind)?.dials ?? [];
  return dials.map((dial, knob) => {
    const name = dialName(kind, dial);
    if (dial.name === 'time' && box.beats !== null)
      return beatKnob(box, { name, knob }, box.beats, beats.length);
    const value = box.dials[dial.name] ?? dial.least;
    return {
      slider: { ...freeKnob(name, knob, placeOf(dial, value)), text: textOf(dial, value) },
      to: (place) => ({ kind: 'dial', id, dial: dial.dial, value: valueAt(dial, place) }),
      step: TURN,
    };
  });
};

const knobsOfReady = ({ ready, beats }: Rack, rig: Rig): readonly EffectKnob[] => {
  const own = ready.find(({ name }) => name === rig.ready)?.sliders ?? [];
  return own.map(({ name, isInBeats }, slider) => {
    const value = rig.sliders[slider] ?? 0;
    return {
      slider: isInBeats ? timeSlider(name, slider, value) : freeKnob(name, slider, value),
      to: (next) => ({ kind: 'slider', slider, value: next }),
      step: isInBeats ? 1 / beats.length : TURN,
    };
  });
};

/** One thing that the sound goes through. */
export type Effect = {
  /** The number of its box. Without one it is a ready-made effect. */
  readonly id: number | null;
  readonly name: string;
  readonly isOff: boolean;
  readonly knobs: readonly EffectKnob[];
  /** What can be chosen in it, such as the way a sound is bent. */
  readonly choices: readonly string[];
  readonly choice: number;
  /** Whether an echo keeps time with the song. Nothing for what is not an echo. */
  readonly isInTime: boolean | undefined;
};

/** Everything that the sound goes through, in this order. */
export const effectsOf = (rack: Rack, rig: Rig | undefined): readonly Effect[] =>
  (rig?.row ?? []).flatMap(({ id, isOff }): Effect[] => {
    if (!rig) return [];
    if (id === null) {
      const name = rig.ready ?? 'Own effect';
      const knobs = knobsOfReady(rack, rig);
      return [{ id, name, isOff, knobs, choices: [], choice: 0, isInTime: undefined }];
    }
    const box = rig.boxes.find((one) => one.id === id);
    if (!box) return [];
    return [
      {
        id,
        name: boxName(box.kind),
        isOff,
        knobs: knobsOfBox(rack, box),
        choices: rack.boxes.find(({ kind }) => kind === box.kind)?.choices ?? [],
        choice: box.choice,
        isInTime: box.kind === 'echo' ? box.beats !== null : undefined,
      },
    ];
  });
