import { inRange } from './notes';
import type { DeckEvent } from './types/DeckEvent';

/** The notes from the left side to the right side: three octaves. */
export const REACH = { least: 48, most: 84 } as const;
/** Every C, to find the way by. */
export const MARKS: readonly number[] = [48, 60, 72, 84];

const WIDTH = REACH.most - REACH.least;

/** Where a note is, from 0 on the left to 1 on the right. */
export const placeOfNote = (note: number) => (note - REACH.least) / WIDTH;

/** Where a hand is. Both go from 0 to 1: to the right, and up. */
export type Hand = { readonly right: number; readonly up: number };

export const noteAt = ({ right }: Hand) => REACH.least + inRange(right) * WIDTH;

/** What the deck plays for a hand. Without one it lets go. */
export const thereminFor = (hand: Hand | undefined): DeckEvent =>
  hand
    ? { kind: 'theremin', pitch: noteAt(hand), volume: inRange(hand.up) }
    : { kind: 'theremin', pitch: REACH.least, volume: 0 };
