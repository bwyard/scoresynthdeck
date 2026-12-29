import { sweepName } from './sweep';
import type { Layer } from './types/Layer';

/** The names of its sounds, or of the knob it turns. A new one has none until something is in it. */
export const layerName = ({ sounds, sweep }: Pick<Layer, 'sounds' | 'sweep'>) =>
  sweep ? sweepName(sweep) : sounds.join(', ') || 'Empty';
