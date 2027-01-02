import { listSlider, type Slider, sliderOf } from './dials';
import { BEAT, lengthName } from './lengths';
import { inRange } from './notes';
import { TURN } from './parts';
import type { Change } from './types/Change';
import type { EffectDial } from './types/EffectDial';
import type { Effects } from './types/Effects';

/** The song as it is by itself. */
export const NO_EFFECTS: Effects = { echo: 0, echoTime: 7 / 12, reverb: 0, room: 0.5 };

/** How far apart the echoes are. The engine has the same six, in the same order. */
export const ECHO_TIMES: readonly string[] = [1 / 4, 1 / 3, 1 / 2, 3 / 4, 1, 2].map((beats) =>
  lengthName(beats * BEAT),
);

type Job = {
  readonly dial: EffectDial;
  readonly name: string;
  readonly ends: [string, string];
};
/** What the first four knobs do on the effects, in their order. */
export const EFFECT_DIALS: readonly Job[] = [
  { dial: 'echo', name: 'Delay', ends: ['Off', 'A lot'] },
  { dial: 'echoTime', name: 'Delay time', ends: ['Short', 'Long'] },
  { dial: 'reverb', name: 'Reverb', ends: ['Off', 'A lot'] },
  { dial: 'room', name: 'Room size', ends: ['Small', 'Hall'] },
];

export const effectName = (dial: EffectDial) =>
  EFFECT_DIALS.find((job) => job.dial === dial)?.name ?? '';

/** A knob that goes through the lengths of [`ECHO_TIMES`]. */
export const timeSlider = (name: string, knob: number, value: number): Slider => {
  const at = Math.min(Math.floor(value * ECHO_TIMES.length), ECHO_TIMES.length - 1);
  return { ...listSlider({ name, knob }, ECHO_TIMES, at), value };
};

export const effectSliders = (effects: Effects): readonly Slider[] =>
  EFFECT_DIALS.map(({ dial, name, ends }, knob) =>
    dial === 'echoTime'
      ? timeSlider(name, knob, effects[dial])
      : sliderOf({ name, ends, choices: [] }, knob, effects[dial]),
  );

/** Sets what a knob does on the effects. Nothing for a knob that does something else. */
export const effectTo = (knob: number, value: number): Change | undefined => {
  const dial = EFFECT_DIALS[knob]?.dial;
  return dial && { kind: 'effect', dial, value: inRange(value) };
};

export const effectBy = (effects: Effects, knob: number, clicks: number) => {
  const dial = EFFECT_DIALS[knob]?.dial;
  return dial && effectTo(knob, effects[dial] + clicks * TURN);
};
