import type { Entry } from './ready';

/** Capitals, spaces and commas make no difference: the screen has only letters to tap. */
const plain = (text: string) => text.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');

/** From the best kind of match to the last. */
const MATCHES: readonly ((entry: Entry, asked: string) => boolean)[] = [
  ({ name }, asked) => plain(name).startsWith(asked),
  ({ name }, asked) => name.split(/\s/).some((word) => plain(word).startsWith(asked)),
  ({ name }, asked) => plain(name).includes(asked),
  ({ group }, asked) => plain(group).includes(asked),
];

/** The sounds with these letters in their name or group. Without letters that is all of them. */
export const find = (entries: readonly Entry[], text: string): readonly Entry[] => {
  const asked = plain(text);
  const rankOf = (entry: Entry) => MATCHES.findIndex((isMatch) => isMatch(entry, asked));
  return MATCHES.flatMap((_, rank) => entries.filter((entry) => rankOf(entry) === rank));
};

/** One place on a page is for the button that goes to the next, unless everything fits. */
const roomFor = (count: number, size: number) => (count > size ? size - 1 : size);
export const pagesOf = (count: number, size: number) =>
  Math.max(1, Math.ceil(count / roomFor(count, size)));
export const pageWith = (at: number, count: number, size: number) =>
  Math.floor(Math.max(at, 0) / roomFor(count, size));
export const onPage = <Item>(items: readonly Item[], size: number, page: number) => {
  const room = roomFor(items.length, size);
  return items.slice(page * room, (page + 1) * room);
};
