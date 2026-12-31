import { createTurns } from './turns';
import type { Song } from './types/Song';

/** With a layer less, or in another part, its number is of another one. */
export const createLayerTurns = (song: () => Pick<Song, 'open' | 'layers'>) => {
  const inTurn = createTurns();
  const whileThere = <Result>(act: () => Result | Promise<Result>) => {
    const { open, layers } = song();
    return inTurn(() => {
      const now = song();
      return now.open === open && now.layers.length >= layers.length ? act() : undefined;
    });
  };
  return { inTurn, whileThere };
};
export type LayerTurns = ReturnType<typeof createLayerTurns>;
