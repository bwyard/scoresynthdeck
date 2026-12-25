import { inRange } from './notes';
import type { DeckEvent } from './types/DeckEvent';
import type { Part } from './types/Part';

/** The part the piano plays. The others are the pads. */
export const PIANO = 0;
export const VOLUME_KNOB = 4;
const TURN = 0.03;

export const partName = (part: number) => (part === PIANO ? 'piano' : `pad ${String(part)}`);

/** Sets one of the four sound knobs, or the last one: the volume. */
export const setKnob = (part: number, knob: number, value: number): DeckEvent =>
  knob === VOLUME_KNOB
    ? { kind: 'volume', part, value: inRange(value) }
    : { kind: 'knob', part, knob, value: inRange(value) };

export const knobValues = (part: Part | undefined) => [...(part?.knobs ?? []), part?.volume ?? 0];

/** What turning a real knob by some clicks does. */
export const turned = (part: number, settings: Part, knob: number, clicks: number) =>
  setKnob(part, knob, (knobValues(settings)[knob] ?? 0) + clicks * TURN);

/** The sound a number of places further, round and round. */
export const soundFurther = (sound: number, by: number, count: number) =>
  (sound + by + count) % count;
