import type { Layer } from './types/Layer';

/** The names of its sounds. A new one has none until something is in it. */
export const layerName = ({ sounds }: Pick<Layer, 'sounds'>) => sounds.join(', ') || 'Empty';
