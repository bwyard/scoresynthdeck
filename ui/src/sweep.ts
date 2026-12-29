import { effectName } from './effects';
import { shapeName } from './shape';
import type { Sweep } from './types/Sweep';
import type { SweepDial } from './types/SweepDial';

const dialName = (dial: SweepDial, knob: string | null) => {
  switch (dial.kind) {
    case 'shape':
      return shapeName(dial.dial);
    case 'effect':
      return effectName(dial.dial);
    case 'knob':
      return knob ?? 'Knob';
  }
};

/** What a slow move is called: the knob, and whose it is unless that is the whole song. */
export const sweepName = ({ dial, knob, sound }: Pick<Sweep, 'dial' | 'knob' | 'sound'>) =>
  [`${dialName(dial, knob)} move`, sound].filter(Boolean).join(': ');

export const isSameDial = (one: SweepDial, other: SweepDial) =>
  JSON.stringify(Object.entries(one).toSorted()) ===
  JSON.stringify(Object.entries(other).toSorted());
