import type { Entry, Place, Shelf } from './ready';

/** A name stays right when the list of sounds changes. Some synths are called like a ready-made sound. */
export type Kept = { readonly list: Place['list']; readonly name: string };

const LISTS: readonly Place['list'][] = ['ready', 'own', 'sample', 'mine'];

const isKept = (thing: unknown): thing is Kept =>
  typeof thing === 'object' &&
  thing !== null &&
  'list' in thing &&
  'name' in thing &&
  LISTS.some((list) => list === thing.list) &&
  typeof thing.name === 'string';

/** The names that were kept, without anything that is damaged. */
export const readKept = (text: string | null): readonly Kept[] => {
  try {
    const kept: unknown = JSON.parse(text ?? '[]');
    return Array.isArray(kept) ? kept.filter(isKept) : [];
  } catch {
    return [];
  }
};

/** A sample or a kept sound can get another name, so it is known by its number. */
export const keptAs = ({ place: { list, at }, name }: Entry): Kept => ({
  list,
  name: list === 'sample' || list === 'mine' ? String(at) : name,
});
export const keyOf = ({ list, name }: Kept) => `${list} ${name}`;

/** Where they are now. Every one is there once, and a sound that no longer exists is not. */
export const foundOn = ({ index }: Shelf, names: readonly Kept[]): readonly Entry[] =>
  [...new Set(names.map(keyOf))].flatMap((key) => index.byName.get(key) ?? []);
