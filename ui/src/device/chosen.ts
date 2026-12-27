import { type DeckSize, DECKS, PLANNED_AT } from './decks';
import { PLANS } from './designs';
import type { Area } from './measurements';
import type { Hole, Plan } from './plan';

/** The groups of things on the front. Tab goes through them in this order. `lower` are buttons below the pads. */
export type Piece =
  | 'screen'
  | 'buttons'
  | 'arrows'
  | 'pads'
  | 'knobs'
  | 'sliders'
  | 'lower'
  | 'keys';
export const USUAL_ORDER: readonly Piece[] = [
  'screen',
  'buttons',
  'arrows',
  'pads',
  'knobs',
  'sliders',
  'lower',
  'keys',
];

/** A deck as it is drawn in the window: everything on its front, with the holes for the sound. */
export type DrawnDeck = DeckSize & {
  readonly soundHoles: readonly Hole[];
  readonly order: readonly Piece[];
  /** How many places for knobs are free before the first one. */
  readonly knobsFrom: number;
  /** Room that is kept for a button without a job yet. */
  readonly free?: Area;
};

/** The design that is chosen of the three in designs.ts. */
export const CHOSEN = 'modules';
export const CHOSEN_PLAN: Plan = PLANS.filter(({ id }) => id === CHOSEN).reduce((plan) => plan);

/** The deck that the computer opens with. All its places, sizes and names come from the design. */
export const CHOSEN_DECK: DrawnDeck = {
  ...CHOSEN_PLAN.deck,
  soundHoles: CHOSEN_PLAN.soundHoles,
  order: USUAL_ORDER,
  knobsFrom: 0,
};

/** One for each screen, to compare. Only the chosen one has a plan, so only that one has its holes. */
export const COMPARED: readonly DrawnDeck[] = DECKS.map((deck, at) =>
  at === PLANNED_AT ? CHOSEN_DECK : { ...deck, soundHoles: [], order: USUAL_ORDER, knobsFrom: 0 },
);
