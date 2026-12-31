import { sweepName } from './sweep';
import type { Layer } from './types/Layer';

export const layerName = ({ sounds, sweep }: Pick<Layer, 'sounds' | 'sweep'>) =>
  sweep ? sweepName(sweep) : sounds.join(', ') || 'Empty';

export const isWaiting = ({ muted, notes, sounds, lines, sweep }: Layer) =>
  !muted && !sweep && [notes, sounds, lines].every((all) => all.length === 0);
