import { type DeckSize, DECKS, PLANNED_AT } from './decks';
import { PLANS } from './designs';
import type { Hole } from './plan';

/** A deck as it is drawn in the window: everything on its front, with the holes for the sound. */
export type DrawnDeck = DeckSize & { readonly soundHoles: readonly Hole[] };

/** The design that is chosen of the three in designs.ts. */
export const CHOSEN = 'modules';

/** The deck that the computer opens with. All its places, sizes and names come from the design. */
export const CHOSEN_DECK: DrawnDeck = PLANS.filter(({ id }) => id === CHOSEN)
  .map(({ deck, soundHoles }) => ({ ...deck, soundHoles }))
  .reduce((deck) => deck);

/** One for each screen, to compare. Only the chosen one has a plan, so only that one has its holes. */
export const COMPARED: readonly DrawnDeck[] = DECKS.map((deck, at) =>
  at === PLANNED_AT ? CHOSEN_DECK : { ...deck, soundHoles: [] },
);
