import { NO_HELP } from './easy';
import { NO_EFFECTS } from './effects';
import { NO_MIX } from './mixing';
import { NO_MIXER } from './strip';
import type { Layer } from './types/Layer';
import type { Song } from './types/Song';

export const STEPS = 16;
/** Time in a song is counted in ticks. */
export const TICKS_IN_BAR = 3840;
export const STEP_TICKS = TICKS_IN_BAR / STEPS;
export const LOOPS: readonly number[] = [1, 2, 3, 4, 5, 6, 7, 8];
export const TEMPO = { least: 60, most: 180 } as const;
const STEPS_IN_BEAT = 4;

/** As it was made: on, and at its own volume. The engine has the same. */
export const AS_MADE = { muted: false, volume: 1, when: 'always' } as const;

export const EMPTY: Song = {
  tempo: 100,
  swing: 0,
  bars: 2,
  grows: false,
  steps: [],
  between: [],
  special: [],
  layers: [],
  beat: AS_MADE,
  beatDifferent: false,
  sections: [{ name: null, title: 'New part', of: null, bars: 2 }],
  open: 0,
  order: [],
  longestMove: 2,
  effects: NO_EFFECTS,
  easy: NO_HELP,
  mix: NO_MIX,
  mixer: NO_MIXER,
  rigs: [],
  points: 0,
  kick: 1,
  canUndo: false,
  samples: [],
};

/** After how many bars a layer begins again. It is never longer than its part. */
export const roundOf = (layer: Pick<Layer, 'bars'> | undefined, { bars }: Pick<Song, 'bars'>) =>
  Math.min(layer?.bars ?? bars, bars);

export const barsText = (bars: number) => `${String(bars)} ${bars === 1 ? 'bar' : 'bars'}`;

/** Where the song is, in words. Steps below zero are the count-in. */
export const placeText = (step: number | null, bars: number) => {
  if (step === null) return 'Stopped';
  if (step < 0) return `Get ready ${String(Math.floor((step + STEPS) / STEPS_IN_BEAT) + 1)}`;
  const bar = Math.floor(step / STEPS) + 1;
  const beat = Math.floor((step % STEPS) / STEPS_IN_BEAT) + 1;
  // A loop that was made shorter just now still plays the bar it is in.
  const all = bar > bars ? '' : ` of ${String(bars)}`;
  return `Bar ${String(bar)}${all}  Beat ${String(beat)}`;
};

/** The step that plays now of something that begins again after some bars. */
export const stepInRound = (step: number | null, bars: number) =>
  step === null || step < 0 ? null : step % (bars * STEPS);
/** The step of the bar that plays now. */
export const stepInBar = (step: number | null) => stepInRound(step, 1);

/** When a song or a loop was saved, from its name. */
export const savedAt = (name: string) =>
  new Date(Number(name.replace(/^[a-z]+-/, '')) * 1000).toLocaleString([], {
    dateStyle: 'medium',
    timeStyle: 'medium',
  });

/** Whether a part plays other notes than its own in the beat. Then every step says which one. */
export const isTune = (steps: readonly (number | null)[], own: number | undefined) =>
  steps.some((note) => note !== null && note !== own);

/** How much of the beat a part plays, in words. Nothing when it plays none of it. */
export const stepsText = (steps: readonly (number | null)[]) => {
  const count = steps.filter((note) => note !== null).length;
  if (count === 0) return '';
  return count === 1 ? '1 step' : `${String(count)} steps`;
};
