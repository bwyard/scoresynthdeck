import type { Area, Item } from './measurements';

/** Another place, and maybe another size, for something on the front or inside. */
type Spot = Partial<Area>;
type Way = readonly [right: number, down: number];
export type Changes = {
  /** Where something is now, by its name. */
  readonly spots: Readonly<Record<string, Spot>>;
  /** How far something goes to the right and down. */
  readonly by: Readonly<Record<string, Way>>;
};

export const at = (x: number, y: number, width = 12, height = 12): Area => ({
  x,
  y,
  width,
  height,
});

export const allBy = (list: readonly Item[], way: Way): Changes['by'] =>
  Object.fromEntries(list.map(({ name }) => [name, way]));

const movedTo = (item: Item, { x = item.x, y = item.y, ...size }: Spot): Item => ({
  ...item,
  ...size,
  x,
  y,
  ...(item.window && {
    window: { ...item.window, x: item.window.x + x - item.x, y: item.window.y + y - item.y },
  }),
});

export const placed =
  ({ spots, by }: Changes) =>
  (item: Item): Item => {
    const [right, down] = by[item.name] ?? [0, 0];
    return movedTo(item, { x: item.x + right, y: item.y + down, ...spots[item.name] });
  };
