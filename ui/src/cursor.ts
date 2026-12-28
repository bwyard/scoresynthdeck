import type { Row, Shown, Spot } from './listing';
import type { Tape } from './tape.svelte';

/** Where somebody is in the list of steps, for everything that does something there. */
export type Cursor = {
  readonly tape: Tape;
  readonly say: (message: string) => void;
  readonly shown: () => Shown;
  readonly show: (shown: Shown) => void;
  /** Whether what is shown has no notes to change. */
  readonly isClosed: () => boolean;
  readonly rows: () => readonly Row[];
  readonly spot: () => Spot;
  /** Goes to a step, without letting it be heard. */
  readonly place: (step: number) => void;
  /** Says later whether somebody is still at the line of now. */
  readonly mark: () => () => boolean;
  /** How many ticks a step of the list takes, and how many steps there are. */
  readonly ticks: () => number;
  readonly count: () => number;
  /** The part whose sound a new note gets, and which note that is. */
  readonly adding: () => { readonly part: number; readonly note: number };
  /** Says so while something is recorded. Then nothing else can be changed. */
  readonly isBusy: () => boolean;
  /** Does one thing after the other. */
  readonly inTurn: <Result>(act: () => Result | Promise<Result>) => Promise<Result>;
};
