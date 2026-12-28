import { CASE, type Box, type Item } from './measurements';

const overlap = (from: number, length: number, otherFrom: number, otherLength: number) =>
  from < otherFrom + otherLength && otherFrom < from + length;

export const collide = (one: Box, other: Box) =>
  overlap(one.x, one.width, other.x, other.width) &&
  overlap(one.y, one.height, other.y, other.height) &&
  overlap(one.z, one.depth, other.z, other.depth);

/** Every two items that want the same place. */
export const collisions = (items: readonly Item[]) =>
  items.flatMap((one, at) =>
    items
      .slice(at + 1)
      .filter((other) => collide(one, other))
      .map((other) => [one.name, other.name] as const),
  );

type Outside = Pick<Box, 'width' | 'height'>;
const isInside = ({ x, y, width, height }: Box, outside: Outside) =>
  x >= CASE.wall &&
  y >= CASE.wall &&
  x + width <= outside.width - CASE.wall &&
  y + height <= outside.height - CASE.wall;

/** What does not fit between the walls of a case of this size. */
export const stickingOut = (items: readonly Item[], outside: Outside) =>
  items.filter((item) => !isInside(item, outside)).map(({ name }) => name);

/** How thick the whole case has to be, with a front and a back. */
export const thickness = (items: readonly Item[]) =>
  Math.max(...items.map(({ z, depth }) => z + depth)) + 2 * CASE.wall;

/** The item that makes the case as thick as it is. */
export const deepest = (items: readonly Item[]) =>
  items.reduce((most, item) => (item.z + item.depth > most.z + most.depth ? item : most));
