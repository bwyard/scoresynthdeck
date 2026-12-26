import { partName } from './parts';
import { FIND } from './ready';
import type { Session } from './session.svelte';

export const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);
const pathThrough = (session: Session, middle: string) => [
  capital(partName(session.selected)),
  middle,
  `${session.nameFor(session.selected) ?? '...'}${session.isChanged ? ', changed' : ''}`,
];

/** The pad or the piano, the group its sound is in, and the sound. */
export const soundPath = (session: Session) => pathThrough(session, session.browsing.home);

export const findPath = (session: Session) => pathThrough(session, FIND);
