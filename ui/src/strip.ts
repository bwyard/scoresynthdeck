import { inRange } from './notes';
import type { Layer } from './types/Layer';
import type { Mixer } from './types/Mixer';
import type { MixerDial } from './types/MixerDial';
import type { Part } from './types/Part';
import type { Speakers } from './types/Speakers';
import type { Strip } from './types/Strip';
import type { StripDial } from './types/StripDial';

/** Changes nothing. The engine has the same. */
export const NO_STRIP: Strip = {
  place: 0.5,
  echo: 0,
  reverb: 0,
};
export const NO_MIXER: Mixer = {
  off: 0,
  isMakingRoom: false,
  room: 0.5,
  kick: null,
};

const MIDDLE = 0.5;
const PERCENT = 100;

/** What can be turned for every sound. */
export type Dial = 'volume' | StripDial;
type Named<Of> = {
  readonly dial: Of;
  readonly name: string;
  readonly ends: [string, string];
  /** Whether it begins in the middle, and what the two sides of that are called. */
  readonly sides?: readonly [string, string];
};
export const DIALS: readonly Named<Dial>[] = [
  { dial: 'volume', name: 'Volume', ends: ['Quiet', 'Loud'] },
  { dial: 'place', name: 'Place', ends: ['Left', 'Right'], sides: ['Left ', 'Right '] },
  { dial: 'echo', name: 'Delay', ends: ['Off', 'A lot'] },
  { dial: 'reverb', name: 'Reverb', ends: ['Off', 'A lot'] },
];
export const WHOLE: readonly Named<MixerDial>[] = [
  { dial: 'room', name: 'Room', ends: ['A little', 'A lot'] },
];

/** Where a sound is heard that has no place of its own. */
const HEARD_FROM: Readonly<Record<Speakers, number>> = { left: 0, both: MIDDLE, right: 1 };
/**
 * The middle for a pad or the keys when all of them have a side. The middle itself would send them to that side, so
 * this is just beside it, too near to hear.
 */
const OWN_MIDDLE = 0.501;
const isMiddle = (place: number) =>
  Math.abs(place - MIDDLE) <= OWN_MIDDLE - MIDDLE + Number.EPSILON;

/** Where a sound is heard: at its own place, or else at the side it was given. */
export const heardAt = (place: number, speakers: Speakers) => {
  if (place === MIDDLE) return HEARD_FROM[speakers];
  return isMiddle(place) ? MIDDLE : place;
};
/** The place a pad or the keys need to be heard there. */
export const placeFor = (heard: number, speakers: Speakers) =>
  heard === MIDDLE && speakers !== 'both' ? OWN_MIDDLE : heard;

/** Where a slider is, in words. */
export const textOf = ({ sides }: Named<unknown>, value: number) => {
  if (!sides) return String(Math.round(value * PERCENT));
  const away = Math.round((value - MIDDLE) * 2 * PERCENT);
  if (away === 0) return 'Middle';
  return `${away < 0 ? sides[0] : sides[1]}${String(Math.abs(away))}`;
};

/** A knob that comes past the middle stops there, where nothing is changed. */
export const turnedTo = ({ sides }: Named<unknown>, value: number, by: number) => {
  const next = value + by;
  const isPast = (value - MIDDLE) * (next - MIDDLE) < 0;
  const isNear = Math.abs(next - MIDDLE) < Math.abs(by) / 2;
  return sides && (isPast || isNear) ? MIDDLE : inRange(next);
};

/** Half a step of the mouse wheel. */
const NEAR = 0.015;
/** A knob that is put near the middle goes into it. Steps of a mouse wheel would go over it. */
export const putAt = ({ sides }: Named<unknown>, value: number) =>
  sides && Math.abs(value - MIDDLE) <= NEAR ? MIDDLE : value;

/** One line of the mixer: the piano keys, a pad, or a layer of the open part. */
export type Which =
  | { readonly kind: 'part'; readonly part: number }
  | { readonly kind: 'layer'; readonly layer: number };
const keyOf = (which: Which) =>
  which.kind === 'part' ? `part ${String(which.part)}` : `layer ${String(which.layer)}`;
export const isSameLine = (a: Which | null, b: Which | null) =>
  a && b ? keyOf(a) === keyOf(b) : a === b;

export const stripOf = (of: Part | Layer | undefined): Strip => of?.strip ?? NO_STRIP;
/** Whether a part is off, by hand and in the beat. */
export const isPartOff = ({ off }: Pick<Mixer, 'off'>, part: number) =>
  Math.floor(off / 2 ** part) % 2 === 1;
