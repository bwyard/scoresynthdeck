import { listSlider, type Slider, sliderOf } from './dials';
import { BEAT, lengthName } from './lengths';
import { inRange } from './notes';
import { TURN } from './parts';
import type { DeckEvent } from './types/DeckEvent';
import type { Movement } from './types/Movement';
import type { MovementDial } from './types/MovementDial';
import type { Part } from './types/Part';
import type { Sound } from './types/Sound';

/** The engine has the same speeds, in the same order. The last six keep time with the song. */
export const SPEEDS: readonly string[] = [
  'Very slow',
  'Slow',
  'Medium',
  'Fast',
  'Very fast',
  '2 bars',
  '1 bar',
  ...[2, 1, 1 / 2, 1 / 4].map((beats) => lengthName(beats * BEAT)),
];
export const KINDS = ['Smooth', 'Zigzag', 'Jump', 'Drift'] as const;
const ALWAYS = ['Pitch', 'Filter', 'Loudness'] as const;
/** The last dial of some sounds, how they fade, is not moved. */
const MOVING_DIALS = 3;

/** A sound that does not move by itself. */
export const STILL: Movement = { what: 0.1, amount: 0, speed: 3.5 / SPEEDS.length, kind: 0.125 };

export const isStill = (movement: Movement) => movement.amount === 0;

/** What can move: always the same three, and then the dials of the sound that are not a list. */
export const targetsOf = (sound: Sound | undefined): readonly string[] => [
  ...ALWAYS,
  ...(sound?.dials ?? [])
    .slice(0, MOVING_DIALS)
    .filter(({ choices }) => choices.length === 0)
    .map(({ name }) => name),
];

/** What the first four knobs do while a sound is made to move, in their order. */
const DIALS: readonly MovementDial[] = ['what', 'amount', 'speed', 'kind'];

const listAt = (name: string, knob: number, names: readonly string[], value: number): Slider => ({
  ...listSlider(
    { name, knob },
    names,
    Math.min(Math.floor(value * names.length), names.length - 1),
  ),
  value,
});

export const movementSliders = (
  part: Part | undefined,
  sound: Sound | undefined,
): readonly Slider[] => {
  const { what, amount, speed, kind } = part?.movement ?? STILL;
  return [
    { ...listAt('Moves', 0, targetsOf(sound), what), isPlainAlone: true },
    sliderOf({ name: 'How much', ends: ['Off', 'A lot'], choices: [] }, 1, amount),
    listAt('How fast', 2, SPEEDS, speed),
    { ...listAt('How', 3, KINDS, kind), isPlainAlone: true },
  ];
};

/** Sets what a knob does while a sound is made to move. Nothing for a knob that does something else. */
export const moveTo = (part: number, knob: number, value: number): DeckEvent | undefined => {
  const dial = DIALS[knob];
  return dial && { kind: 'movement', part, dial, value: inRange(value) };
};

export const moveBy = (part: number, { movement }: Part, knob: number, clicks: number) => {
  const dial = DIALS[knob];
  return dial && moveTo(part, knob, movement[dial] + clicks * TURN);
};
