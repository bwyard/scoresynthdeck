import { type Slider, sliderOf } from './dials';
import { inRange } from './notes';
import { TURN } from './parts';
import type { DeckEvent } from './types/DeckEvent';
import type { Dial } from './types/Dial';
import type { Part } from './types/Part';
import type { Shape } from './types/Shape';
import type { ShapeDial } from './types/ShapeDial';

/** A sound as it is by itself. */
export const PLAIN: Shape = { attack: 0, release: 0.5, cutoff: 1, resonance: 0 };

/** What the first four knobs do while a sound is shaped, in their order. */
const DIALS: readonly (Omit<Dial, 'choices'> & { readonly dial: ShapeDial })[] = [
  { dial: 'attack', name: 'Start', ends: ['At once', 'Slow'] },
  { dial: 'release', name: 'Fade', ends: ['Short', 'Long'] },
  { dial: 'cutoff', name: 'Filter', ends: ['Dark', 'Open'] },
  { dial: 'resonance', name: 'Edge', ends: ['Smooth', 'Sharp'] },
];

export const isSameShape = (a: Shape, b: Shape) => DIALS.every(({ dial }) => a[dial] === b[dial]);

export const shapeSliders = (part: Part | undefined): readonly Slider[] =>
  DIALS.map(({ dial, name, ends }, knob) =>
    sliderOf({ name, ends, choices: [] }, knob, (part?.shape ?? PLAIN)[dial]),
  );

/** Sets what a knob does while a sound is shaped. Nothing for a knob that does something else. */
export const shapeTo = (part: number, knob: number, value: number): DeckEvent | undefined => {
  const dial = DIALS[knob]?.dial;
  return dial && { kind: 'shape', part, dial, value: inRange(value) };
};

export const shapeBy = (part: number, { shape }: Part, knob: number, clicks: number) => {
  const dial = DIALS[knob]?.dial;
  return dial && shapeTo(part, knob, shape[dial] + clicks * TURN);
};
