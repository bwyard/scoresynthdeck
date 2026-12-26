import { partName } from './parts';
import { OWN } from './ready';
import type { Session } from './session.svelte';

const capital = (text: string) => text.charAt(0).toUpperCase() + text.slice(1);

/** The pad or the piano, the group its sound is in, and the sound. */
export const soundPath = (session: Session) => [
  capital(partName(session.selected)),
  session.groups[session.homeOf(session.selected)]?.name ?? OWN,
  `${session.nameFor(session.selected) ?? '...'}${session.isChanged ? ', changed' : ''}`,
];
