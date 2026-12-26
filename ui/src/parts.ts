import { inRange } from './notes';
import type { DeckEvent } from './types/DeckEvent';
import type { Part } from './types/Part';

/** The part the piano plays. The others are the pads. */
export const PIANO = 0;
export const VOLUME_KNOB = 4;
/** How far one click of a real knob goes. */
export const TURN = 0.03;

export const partName = (part: number) => (part === PIANO ? 'piano' : `pad ${String(part)}`);

/** So far round the colours that pads beside each other never look the same. */
const COLOUR_TURN = 137.5;
/** Every part has its own colour, wherever it is shown. Dark words can be read on all of them. */
export const colourOf = (part: number) => `hsl(${String((part * COLOUR_TURN) % 360)} 75% 74%)`;

/** Sets one of the four sound knobs, or the last one: the volume. */
export const setKnob = (part: number, knob: number, value: number): DeckEvent =>
  knob === VOLUME_KNOB
    ? { kind: 'volume', part, value: inRange(value) }
    : { kind: 'knob', part, knob, value: inRange(value) };

export const knobValues = (part: Part | undefined) => [...(part?.knobs ?? []), part?.volume ?? 0];

/** What turning a real knob by some clicks does. */
export const turned = (part: number, settings: Part, knob: number, clicks: number) =>
  setKnob(part, knob, (knobValues(settings)[knob] ?? 0) + clicks * TURN);
